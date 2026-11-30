import { listen } from "@tauri-apps/api/event";
import { createWindow } from "./windowCreator";
import { invoke } from "@tauri-apps/api/core";
import { Theme } from "../bindings/Theme";

export async function initSettingsTab() {
  const audioSettingsButton = document.getElementById("audio-settings-button");
  const librarySettingsButton = document.getElementById("library-settings-button");
  const customizationSettingsButton = document.getElementById("customization-settings-button");

  audioSettingsButton!.addEventListener("click", async () => {
    await createWindow("audio-settings");
  });

  librarySettingsButton!.addEventListener("click", async () => {
    await createWindow("library-settings");
  });

  customizationSettingsButton!.addEventListener("click", async () => {
    await createWindow("customization-settings");
  });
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
}
