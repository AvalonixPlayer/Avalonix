import { invoke } from "@tauri-apps/api/core";
import { Theme } from "../../bindings/Theme";
import { initSliders, updateSlider } from "../slider";


window.addEventListener("DOMContentLoaded", async () => {
  await init();
});

async function init() {
  await fillCusomization();
}

async function fillCusomization() {
  await initSliders();

  await loadCustomization();

  const mainColor = document.getElementById("main-color") as HTMLInputElement;
  const accentColor = document.getElementById("accent-color") as HTMLInputElement;
  const fontSize = document.getElementById("font-size") as HTMLInputElement;
  const save = document.getElementById("save-settings-button");

  const theme = await invoke<Theme>("get_theme");

  mainColor.value = theme.main_color;
  accentColor.value = theme.accent_color;

  mainColor.addEventListener("change", async () => {
    theme.main_color = mainColor.value;
  });

  accentColor.addEventListener("change", () => {
    theme.accent_color = accentColor.value;
  });

  fontSize.addEventListener("change", () => {
    updateSlider(fontSize);
    theme.font_size = Number.parseFloat(fontSize.value) / 100;
  });

  save!.addEventListener("click", async ()=> {
    await invoke("set_theme", { theme: theme });
    localStorage.setItem('updateTheme', "");
    await loadCustomization();
  })
}

export async function loadCustomization() {
  const theme = await invoke<Theme>("get_theme");
  document.documentElement.style.setProperty("--first-color", theme.main_color);
  document.documentElement.style.setProperty("--accent-color", theme.accent_color);
  document.documentElement.style.setProperty("--font-mult", theme.font_size.toString());
}
