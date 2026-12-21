export const RELEASES_URL = "https://github.com/vospea/rl-tracker/releases/latest";
/**
 * The newest desktop clients: GitHub redirects these to the files in the latest release (the workflow always names
 * them so). Friends pick one: the full client has the dashboard in its window, the small one only uploads.
 */
export const FULL_DOWNLOAD_URL = `${RELEASES_URL}/download/rl-tracker-full.exe`;
export const SMALL_DOWNLOAD_URL = `${RELEASES_URL}/download/rl-tracker-app.exe`;
