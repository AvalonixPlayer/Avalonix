import { invoke } from "@tauri-apps/api/core";
import { Theme } from "../../bindings/Theme";
import { initSliders, updateSlider } from "../slider";
import { loadTheme, themeProcess } from "../settings";

const STANDARD_FONTS: Record<string, string> = {
  'Arial': 'Arial',
  'Fantasy': 'fantasy',
  'Science Gothic' : 'Science Gothic',
  'Sofia' : 'Sofia',
  'Roboto' : 'Roboto',
  'Edu VIC WA NT Hand' : 'Edu VIC WA NT Hand',
  'Roboto Mono' : 'Roboto Mono',
  'Mono': 'Mono',
  'Grenze Gotisch': 'Grenze Gotisch',
  'Metal Mania': 'Metal Mania',
  'Black Ops One': 'Black Ops One',
  'Permanent Marker': 'Permanent Marker',
  'Luckiest Guy': 'Luckiest Guy',
};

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
  const fontFamilySelect = document.getElementById("font-familyes") as HTMLSelectElement;
  await fillFontsList();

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

  save!.addEventListener("click", async () => {
    await invoke("set_theme", { theme: theme });
  });

  async function fillFontsList() {
    fontFamilySelect.innerHTML = "";

    downloadFonts();

    Object.values(STANDARD_FONTS).forEach((font) => {
      const option = document.createElement('option') as HTMLOptionElement;
      option.value = font;
      const text = document.createElement('h4') as HTMLElement;
      text.textContent = font;

      option.appendChild(text);
      text.style.fontFamily = `${font}, Arial, serif`;;
      fontFamilySelect.append(option);
    });

    fontFamilySelect.addEventListener("change", async () => {
      theme.font_famaly = fontFamilySelect.value;
      await invoke("set_theme", { theme: theme });
    })
  }
}

function downloadFonts() {
  const head = document.querySelector("head");

  Object.values(STANDARD_FONTS).forEach((fontName) => {
    const gf = `<link rel="stylesheet" id="google-fonts" href="https://fonts.googleapis.com/css?family=${fontName}">`;
    head?.insertAdjacentHTML("beforeend", gf);
  })

}
