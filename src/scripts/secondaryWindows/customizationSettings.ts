import { invoke } from "@tauri-apps/api/core";
import { Theme } from "../../bindings/Theme";
import { initSliders, updateSlider } from "../slider";
import { loadTheme, themeProcess } from "../settings";


window.addEventListener("DOMContentLoaded", async () => {
  await init();
});

export async function initCustomizationSettings() {
  await fillCusomization();
  await themeProcess();
}

async function fillCusomization() {
  await initSliders();
  await loadTheme();

  const mainColor = document.getElementById("main-color") as HTMLInputElement;
  const accentColor = document.getElementById("accent-color") as HTMLInputElement;
  const fontSize = document.getElementById("font-size") as HTMLInputElement;
  const save = document.getElementById("apply-customization-settings-button");

  const theme = await invoke<Theme>("get_theme");

  mainColor.value = theme.main_color;
  accentColor.value = theme.accent_color;

  mainColor.addEventListener("change", async () => {
    theme.main_color = mainColor.value;
  });

  accentColor.addEventListener("change", () => {
    theme.accent_color = accentColor.value;
  });

  fontSize.value = (theme.font_size * 100).toString();
  updateSlider(fontSize);
  fontSize.addEventListener("change", () => {
    updateSlider(fontSize);
    theme.font_size = Number.parseFloat(fontSize.value) / 100;
  });

  save!.addEventListener("click", async ()=> {
    await invoke("set_theme", { theme: theme });
    localStorage.setItem('updateTheme', "");
  })
}
