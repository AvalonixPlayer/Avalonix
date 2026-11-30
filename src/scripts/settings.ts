import { createWindow } from "./windowCreator";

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
