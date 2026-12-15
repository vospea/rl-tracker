//! Reads MMR from a screenshot of the post-match scoreboard. Each player row
//! shows "+9  661" left of the name; rows are matched to the players we already
//! know from the Stats API by name (fuzzy, OCR mixes up 0/O, 1/l, 9/g) with the
//! score as a tiebreak, so it doesn't matter where your row is.

use anyhow::Result;
use image::{imageops, RgbaImage};

use crate::ocr::{self, Word};
use crate::summary::PlayerLine;

/// Where the MMR column is on a 16:9 scoreboard, as fractions of the image.
const MMR_COLUMN: (f32, f32, f32, f32) = (0.18, 0.335, 0.22, 0.75);
/// Where the player names are (also read on their own: on the orange rows the
/// whole-image pass often misses them).
const NAME_COLUMN: (f32, f32, f32, f32) = (0.33, 0.56, 0.22, 0.75);

/// Reads MMR from a scoreboard screenshot: one OCR pass over the whole image
/// (names and scores), plus two passes over the MMR column alone (enlarged;
/// as-is and high-contrast), whose numbers are combined by vote.
pub fn read_screenshot(img: &RgbaImage, players: &[PlayerLine], winner_team: Option<u8>) -> Result<Vec<Reading>> {
    let mut table = ocr::recognize_scaled(img, 2160)?;
    // The whole-image pass votes on MMR numbers too.
    let mut column = table.clone();
    // Enough to make the digits ~60 px tall at any resolution.
    column.extend(read_area(img, MMR_COLUMN, 3.0)?);
    table.extend(read_area(img, NAME_COLUMN, 2.0)?);
    Ok(read_mmr_from(&table, &column, players, winner_team))
}

/// OCR of one area (fractions of the image), enlarged `zoom` times as seen at
/// 1440p, as-is and high-contrast; positions are in image pixels.
fn read_area(img: &RgbaImage, (fx0, fx1, fy0, fy1): (f32, f32, f32, f32), zoom: f32) -> Result<Vec<Word>> {
    let (w, h) = img.dimensions();
    let (x0, y0) = ((w as f32 * fx0) as u32, (h as f32 * fy0) as u32);
    let (cw, ch) = ((w as f32 * (fx1 - fx0)) as u32, (h as f32 * (fy1 - fy0)) as u32);
    let crop = imageops::crop_imm(img, x0, y0, cw, ch).to_image();
    let scale = (zoom * 1440.0 / h as f32).max(1.0);
    let big = imageops::resize(&crop, (cw as f32 * scale) as u32, (ch as f32 * scale) as u32, imageops::FilterType::CatmullRom);
    let mut words = Vec::new();
    for prepared in [high_contrast(&big), big] {
        for mut word in ocr::recognize(&prepared)? {
            word.x = word.x / scale + x0 as f32;
            word.y = word.y / scale + y0 as f32;
            word.w /= scale;
            word.h /= scale;
            words.push(word);
        }
    }
    Ok(words)
}

/// Dark text on white, which Windows OCR reads best: invert and threshold.
fn high_contrast(img: &RgbaImage) -> RgbaImage {
    let mut gray = imageops::grayscale(img);
    for p in gray.pixels_mut() {
        p.0[0] = if 255 - p.0[0] < 150 { 0 } else { 255 };
    }
    image::DynamicImage::ImageLuma8(gray).to_rgba8()
}

/// MMR read for one player (index into the match's players).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub player: usize,
    pub mmr: i64,
    pub change: Option<i64>,
}

/// `winner_team`: used for the sign of the change (the minus is often lost by OCR).
pub fn read_mmr(words: &[Word], players: &[PlayerLine], winner_team: Option<u8>) -> Vec<Reading> {
    read_mmr_from(words, words, players, winner_team)
}

/// `table`: words of the whole scoreboard (names, scores); `mmr_words`: where
/// to look for MMR numbers (may contain several readings of the same row).
pub fn read_mmr_from(table: &[Word], mmr_words: &[Word], players: &[PlayerLine], winner_team: Option<u8>) -> Vec<Reading> {
    let words = table;
    // MMR sits left of the names; the SCORE column header tells us where the table is.
    let score_header = words.iter().filter(|w| w.text.eq_ignore_ascii_case("SCORE")).min_by(|a, b| a.x.total_cmp(&b.x));
    let score_x = score_header.map_or(f32::NAN, |w| w.x);
    // A number counts as a player's score only under the SCORE header (not ping, goals...).
    let in_score_column = |w: &Word| {
        score_header.is_none_or(|hd| ((w.x + w.w / 2.0) - (hd.x + hd.w / 2.0)).abs() <= hd.w)
    };
    let max_mmr_x = if score_x.is_nan() {
        words.iter().map(|w| w.x + w.w).fold(0.0, f32::max) * 0.35
    } else {
        score_x * 0.6
    };

    struct Row<'a> {
        y: f32,
        h: f32,
        mmrs: Vec<i64>,
        changes: Vec<i64>,
        words: Vec<&'a Word>,
    }
    let mut rows: Vec<Row> = Vec::new();
    for w in mmr_words {
        if w.x >= max_mmr_x {
            continue;
        }
        let Some((change_in_word, mmr)) = mmr_in(&w.text) else { continue };
        let (cy, tol) = (w.center_y(), w.h * 0.9);
        let same_row = |o: &&Word| (o.center_y() - cy).abs() <= tol;
        let change = change_in_word.or_else(|| {
            mmr_words
                .iter()
                .filter(same_row)
                .filter(|o| o.x < w.x && o.x > w.x - w.h * 5.0)
                .filter_map(|o| small_number(&o.text))
                .next()
        });
        match rows.iter_mut().find(|r| (r.y - cy).abs() <= tol.max(r.h * 0.9)) {
            Some(row) => {
                row.mmrs.push(mmr);
                row.changes.extend(change);
            }
            None => {
                let rest = words.iter().filter(same_row).filter(|o| o.x > max_mmr_x.min(w.x + w.w)).collect();
                rows.push(Row { y: cy, h: w.h, mmrs: vec![mmr], changes: change.into_iter().collect(), words: rest });
            }
        }
    }
    let rows: Vec<_> = rows
        .into_iter()
        .map(|r| (vote(&r.mmrs).unwrap_or_default(), vote(&r.changes), r.words))
        .collect();

    // Score every (row, player) pair; take the best pairs first.
    let mut pairs = Vec::new();
    for (ri, row) in rows.iter().enumerate() {
        for (pi, p) in players.iter().enumerate() {
            let name = name_similarity(&row.2, &p.name);
            let score_hit = row
                .2
                .iter()
                .any(|w| in_score_column(w) && leading_number(&normalize_digits(&w.text)) == Some(p.score));
            // Without a readable name, a score no one else has is enough.
            let unique_score = players.iter().filter(|o| o.score == p.score).count() == 1;
            let total = name + if score_hit { 0.5 } else { 0.0 };
            if name >= 0.75 || (score_hit && (name >= 0.4 || unique_score)) {
                pairs.push((total, ri, pi));
            }
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (mut used_rows, mut used_players) = (vec![false; rows.len()], vec![false; players.len()]);
    let mut out = Vec::new();
    for (_, ri, pi) in pairs {
        if used_rows[ri] || used_players[pi] {
            continue;
        }
        used_rows[ri] = true;
        used_players[pi] = true;
        let p = &players[pi];
        let sign = match winner_team {
            Some(t) if t == p.team_num => 1,
            Some(_) => -1,
            None => 1,
        };
        out.push(Reading { player: pi, mmr: rows[ri].0, change: rows[ri].1.map(|c| c * sign) });
    }
    out.sort_by_key(|r| r.player);
    out
}

/// An MMR (3-4 digits, 100-4000) in a word, with a change written in front of
/// it in the same word if OCR merged them: "661.i." → (None, 661),
/// "'+9—669.i-" → (Some(9), 669). Changes alone ("+9", "-21") are not MMRs.
fn mmr_in(text: &str) -> Option<(Option<i64>, i64)> {
    let runs: Vec<&str> = text.split(|c: char| !c.is_ascii_digit()).filter(|r| !r.is_empty()).collect();
    let (pos, mmr) = runs
        .iter()
        .enumerate()
        .find_map(|(i, r)| (r.len() >= 3 && r.len() <= 4).then(|| r.parse::<i64>().ok()).flatten().filter(|n| (100..=4000).contains(n)).map(|n| (i, n)))?;
    let change = if pos > 0 { runs[pos - 1].parse::<i64>().ok().filter(|c| *c < 200) } else { None };
    Some((change, mmr))
}

/// "+9", "-21", "¯17", "-g" (OCR for 9) → the size of the change.
fn small_number(text: &str) -> Option<i64> {
    let t: String = text.trim_start_matches(|c: char| !c.is_ascii_alphanumeric()).chars().map(|c| if c == 'g' { '9' } else { c }).collect();
    leading_number(&t).filter(|n| *n < 200)
}

/// Most common value (first seen wins a tie).
fn vote(values: &[i64]) -> Option<i64> {
    let mut best: Option<(i64, usize)> = None;
    for v in values {
        let n = values.iter().filter(|o| *o == v).count();
        if best.is_none_or(|(_, bn)| n > bn) {
            best = Some((*v, n));
        }
    }
    best.map(|(v, _)| v)
}

/// "452" → 452; "4ØØ" goes through `normalize_digits` first.
fn leading_number(text: &str) -> Option<i64> {
    let digits: String = text.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() { None } else { digits.parse().ok() }
}

fn normalize_digits(text: &str) -> String {
    text.chars().map(|c| match c { 'Ø' | 'ø' | 'O' | 'o' => '0', c => c }).collect()
}

/// Lowercase, no spaces or punctuation, and OCR lookalikes folded together.
fn fold(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ø' | 'o' | 'd' | 'q' => '0',
            'l' | 'i' | '|' | 'j' => '1',
            'g' => '9',
            's' => '5',
            'z' => '2',
            'b' => '8',
            c => c,
        })
        .collect()
}

/// Best similarity (0..1) between a player name and the row's words (single
/// words and runs of up to 3, so names with spaces work); clan tags are skipped.
fn name_similarity(words: &[&Word], name: &str) -> f64 {
    let target = fold(name);
    if target.is_empty() {
        return 0.0;
    }
    let mut ws: Vec<&&Word> = words.iter().filter(|w| !w.text.starts_with('[') && !w.text.ends_with(']')).collect();
    ws.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut best = 0.0f64;
    for i in 0..ws.len() {
        let mut joined = String::new();
        for w in ws.iter().skip(i).take(3) {
            joined.push_str(&w.text);
            best = best.max(similarity(&fold(&joined), &target));
        }
    }
    best
}

fn similarity(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let longest = a.len().max(b.len());
    if longest == 0 {
        return 1.0;
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    1.0 - prev[b.len()] as f64 / longest as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str, x: f32, y: f32, h: f32) -> Word {
        Word { text: text.into(), x, y, w: text.chars().count() as f32 * h * 0.55, h }
    }

    fn player(name: &str, team: u8, score: i64) -> PlayerLine {
        PlayerLine {
            name: name.into(),
            primary_id: format!("Epic|{name}|0"),
            team_num: team,
            score,
            goals: 0,
            shots: 0,
            assists: 0,
            saves: 0,
            demos: 0,
            touches: 0,
            on_local_team: team == 0,
            is_me: name == "WhoaTJ",
            mmr: None,
            mmr_change: None,
        }
    }

    /// Words Windows OCR returned for a real 3840x2160 scoreboard screenshot.
    fn sample_words() -> Vec<Word> {
        vec![
        w("SCORE", 2051.0, 557.0, 24.0),
        w("GOALS", 2248.0, 557.0, 24.0),
        w("ASSISTS", 2435.0, 557.0, 24.0),
        w("SAVES", 2644.0, 557.0, 24.0),
        w("SHOTS", 2840.0, 557.0, 24.0),
        w("PING", 2993.0, 557.0, 24.0),
        w("C137]", 1398.0, 612.5, 43.0),
        w("WhoaTJ", 1524.0, 612.0, 38.0),
        w("+9", 883.0, 642.0, 34.0),
        w("661.i.", 979.0, 626.0, 50.0),
        w("@", 1942.0, 619.0, 62.0),
        w("452", 2055.0, 636.5, 35.0),
        w("2", 2281.0, 637.5, 33.0),
        w("1", 2678.0, 637.5, 33.0),
        w("4", 2869.0, 637.5, 33.0),
        w("PREME", 1418.0, 668.0, 22.0),
        w("RIVAL", 1515.0, 666.5, 23.0),
        w("Klaim2Phame", 1508.0, 721.5, 37.0),
        w("BA]", 1424.0, 722.5, 43.0),
        w("+9", 877.0, 750.0, 34.0),
        w("683.i.", 974.0, 735.0, 50.0),
        w("436", 2054.0, 745.0, 34.0),
        w("2", 2282.0, 745.5, 33.0),
        w("1", 2482.0, 745.5, 33.0),
        w("1", 2679.0, 745.5, 33.0),
        w("4", 2870.0, 745.5, 33.0),
        w("RA", 1420.0, 776.5, 23.0),
        w("FARMER", 1463.0, 776.5, 23.0),
        w("RSA]", 1399.0, 830.5, 43.0),
        w("BloodOiner014g", 1512.0, 829.5, 37.0),
        w("4ØØ", 2050.0, 853.0, 34.0),
        w("2", 2281.0, 853.0, 34.0),
        w("1", 2482.0, 853.5, 33.0),
        w("3", 2871.0, 853.0, 34.0),
        w("LEAVING", 147.0, 998.5, 43.0),
        w("BE", 474.0, 996.5, 43.0),
        w("IN", 399.0, 999.0, 42.0),
        w("SCORE", 2051.0, 1060.5, 23.0),
        w("GOALS", 2248.0, 1060.5, 23.0),
        w("ASSISTS", 2435.0, 1060.5, 23.0),
        w("SAVES", 2644.0, 1060.5, 23.0),
        w("SHOTS", 2840.0, 1061.0, 24.0),
        w("PING", 2993.0, 1060.5, 23.0),
        w("PLAY", 102.0, 1114.5, 31.0),
        w("AGAIN", 213.0, 1113.0, 32.0),
        w("Ztrain3535", 1601.0, 1119.0, 34.0),
        w("691.i.", 979.0, 1129.0, 52.0),
        w("X", 1386.0, 1137.0, 40.0),
        w("519", 2059.0, 1140.0, 34.0),
        w("2", 2281.0, 1139.5, 33.0),
        w("1", 2678.0, 1139.5, 33.0),
        w("4", 2869.0, 1139.5, 33.0),
        w("¯", 880.0, 1164.0, 4.0),
        w("17", 899.0, 1145.5, 33.0),
        w("S17", 1459.0, 1170.5, 19.0),
        w("TOURNAMENT", 1548.0, 1170.5, 19.0),
        w("WINNER", 1705.0, 1170.5, 19.0),
        w("•", 104.0, 1205.5, 45.0),
        w("CHANGE", 166.0, 1213.0, 30.0),
        w("PLAYLIST/TRAINING", 336.0, 1212.0, 32.0),
        w("[DINO]", 1461.0, 1233.0, 36.0),
        w("J", 1583.0, 1235.0, 28.0),
        w("Money42Ø69546", 1616.0, 1235.0, 38.0),
        w("-21", 880.0, 1253.0, 34.0),
        w("591...", 980.0, 1247.5, 41.0),
        w("196", 2058.0, 1248.0, 34.0),
        w("1", 2285.0, 1248.0, 34.0),
        ]
    }

    #[test]
    fn reads_mmr_from_a_real_scoreboard() {
        // Order differs from the screen on purpose: rows are matched by name/score.
        let players = vec![
            player("Ztrain3535", 1, 519),
            player("WhoaTJ", 0, 452),
            player("BloodDinero149", 0, 400),
            player("J Money42069546", 1, 196),
            player("Klaim2Phame", 0, 436),
            player("ObiWanSpumoni", 1, 166),
        ];
        let got = read_mmr(&sample_words(), &players, Some(0));
        let by_name = |n: &str| got.iter().find(|r| players[r.player].name == n).map(|r| (r.mmr, r.change));
        assert_eq!(by_name("WhoaTJ"), Some((661, Some(9))));
        assert_eq!(by_name("Klaim2Phame"), Some((683, Some(9))));
        assert_eq!(by_name("Ztrain3535"), Some((691, Some(-17))), "minus read from the result");
        assert_eq!(by_name("J Money42069546"), Some((591, Some(-21))));
        // These rows were too dim (players who left) for OCR in this screenshot.
        assert_eq!(by_name("BloodDinero149"), None);
        assert_eq!(by_name("ObiWanSpumoni"), None);
    }

    #[test]
    fn fuzzy_names() {
        assert!(similarity(&fold("BloodOiner014g"), &fold("BloodDinero149")) > 0.8);
        assert!(similarity(&fold("Money42Ø69546"), &fold("Money42069546")) > 0.95);
        assert!(similarity(&fold("Ztrain3535"), &fold("WhoaTJ")) < 0.3);
    }
}
