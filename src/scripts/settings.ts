import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { Theme } from "../bindings/Theme";
import { initCustomizationSettings } from "./secondaryWindows/customizationSettings";
import { initLibrarySettings } from "./secondaryWindows/librarySettings";
import { initAudioSettings } from "./secondaryWindows/audioSettings";

export async function initSettingsTab() {
  await initLibrarySettings();
  await initCustomizationSettings();
  await initAudioSettings();
}

export async function themeProcess() {
  await listen("theme-updated", async () =>
  {
    await loadTheme();
  })
}

export async function loadTheme() {
  const theme = await invoke<Theme>("get_theme");
  document.documentElement.style.setProperty("--first-color", theme.main_color);
  document.documentElement.style.setProperty("--accent-color", theme.accent_color);
  document.documentElement.style.setProperty("--font-mult", theme.font_size.toString());
  document.documentElement.style.setProperty("--font-family", `${theme.font_famaly}, Arial, sans-serif`);
}
