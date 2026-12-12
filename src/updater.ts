import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { invoke, isTauri } from "@tauri-apps/api/core";

async function updaterAvailable(): Promise<boolean> {
  if (!isTauri()) return false;
  try {
    return await invoke<boolean>("updater_available");
  } catch {
    return false;
  }
}

/** The available update, or null (up to date, dev build, or offline). */
export async function checkForUpdate(): Promise<Update | null> {
  // Dev builds run against the working copy, which is usually ahead of the
  // newest release; polling GitHub from `tauri dev` would nag forever.
  // Web mode updates by redeploying the server, not in place.
  if (!import.meta.env.PROD || !(await updaterAvailable())) {
    return null;
  }
  try {
    return await check();
  } catch {
    // Offline or the release feed is unreachable — never surface this; the
    // check runs again on next launch.
    return null;
  }
}

/**
 * Menu-triggered check: no dev gate, and errors propagate — a silent miss
 * would make Check for Updates… feel broken.
 */
export async function checkForUpdateNow(): Promise<Update | null> {
  if (!(await updaterAvailable())) throw new Error("Updates are unavailable on this platform");
  return check();
}

/** Download and install the update, then restart into the new version. */
export async function installAndRelaunch(update: Update): Promise<void> {
  if (!(await updaterAvailable())) throw new Error("Updates are unavailable on this platform");
  await update.downloadAndInstall();
  await relaunch();
}
