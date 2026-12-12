import { afterEach, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  check: vi.fn(),
  relaunch: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke: mocks.invoke }));
vi.mock("@tauri-apps/plugin-updater", () => ({ check: mocks.check }));
vi.mock("@tauri-apps/plugin-process", () => ({ relaunch: mocks.relaunch }));

import { checkForUpdate, checkForUpdateNow, installAndRelaunch } from "./updater";
import type { Update } from "@tauri-apps/plugin-updater";

afterEach(() => {
  vi.unstubAllEnvs();
  vi.clearAllMocks();
});

it("never calls the updater on Windows in production", async () => {
  vi.stubEnv("PROD", true);
  mocks.invoke.mockResolvedValue(false);
  const downloadAndInstall = vi.fn();
  expect(await checkForUpdate()).toBeNull();
  await expect(checkForUpdateNow()).rejects.toThrow("unavailable");
  await expect(installAndRelaunch({ downloadAndInstall } as unknown as Update)).rejects.toThrow("unavailable");
  expect(mocks.check).not.toHaveBeenCalled();
  expect(downloadAndInstall).not.toHaveBeenCalled();
  expect(mocks.relaunch).not.toHaveBeenCalled();
});

it("checks for updates when the desktop host supports them", async () => {
  vi.stubEnv("PROD", true);
  mocks.invoke.mockResolvedValue(true);
  mocks.check.mockResolvedValue(null);
  expect(await checkForUpdate()).toBeNull();
  expect(mocks.check).toHaveBeenCalledOnce();
});
