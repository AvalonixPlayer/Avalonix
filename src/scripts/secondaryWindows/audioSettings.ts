import { invoke } from "@tauri-apps/api/core";
import { updateSlider } from "../slider";
import { EqualizerSettings } from "../../bindings/EqualizerSettings";

export async function initAudioSettings() {
  await initSliders();
}

async function initSliders() {
  const sliders = Array.from(document.getElementsByClassName("equalizer-range"));
  const equalizer = await invoke<EqualizerSettings>("get_equalizer");
  const reset = document.getElementById("reset-equalizer");

  reset?.addEventListener("click", async () => {
    sliders.forEach((s, x) => {
      (s as HTMLInputElement).value = "0";
      equalizer.bands_freqs[x] = Number.parseFloat((s as HTMLInputElement).value);
      updateSlider((s as HTMLInputElement));
    });

    await invoke("update_equalizer", { equalizer: equalizer });
  });

  sliders.forEach(async (slider, i) => {
    (slider as HTMLInputElement).value = equalizer.bands_freqs[i].toString();
    updateSlider(slider as HTMLInputElement);
    (slider as HTMLInputElement).addEventListener("change", async () => {
      updateSlider(slider as HTMLInputElement);

      sliders.forEach((s,x) => {
        equalizer.bands_freqs[x] = Number.parseFloat((s as HTMLInputElement).value);
      });

      await invoke("update_equalizer", { equalizer: equalizer });
    });
  })
}
