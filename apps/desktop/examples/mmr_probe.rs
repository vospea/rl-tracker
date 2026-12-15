//! Reads MMR from a scoreboard screenshot for the given players:
//! `cargo run --example mmr_probe -- shot.png "Name:team:score" ... [--winner 0]`
use rl_tracker::summary::PlayerLine;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: mmr_probe <png> Name:team:score... [--winner N]");
    let (mut players, mut winner) = (Vec::new(), None);
    while let Some(a) = args.next() {
        if a == "--winner" {
            winner = args.next().map(|w| w.parse().unwrap());
            continue;
        }
        let parts: Vec<&str> = a.rsplitn(3, ':').collect();
        players.push(PlayerLine {
            name: parts[2].into(), primary_id: String::new(), team_num: parts[1].parse()?, score: parts[0].parse()?,
            goals: 0, shots: 0, assists: 0, saves: 0, demos: 0, touches: 0, on_local_team: false, is_me: false,
            mmr: None, mmr_change: None,
        });
    }
    let img = image::open(&path)?.to_rgba8();
    let started = std::time::Instant::now();
    let readings = rl_tracker::scoreboard::read_screenshot(&img, &players, winner)?;
    println!("{}x{} in {:?}", img.width(), img.height(), started.elapsed());
    for (i, p) in players.iter().enumerate() {
        match readings.iter().find(|r| r.player == i) {
            Some(r) => println!("  {:<18} {:>5} {:>+4}", p.name, r.mmr, r.change.unwrap_or(0)),
            None => println!("  {:<18}     -", p.name),
        }
    }
    Ok(())
}
