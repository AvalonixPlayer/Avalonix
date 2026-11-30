import { fillAlbumsLibrary } from "./scripts/albumsCreator";
import { updateLibrary } from "./scripts/library";
import { initPlayqueueControll } from "./scripts/playQueue";
import { resize } from "./scripts/resizeControll";
import { loadCustomization } from "./scripts/secondaryWindows/customizationSettings";
import { initSettingsTab } from "./scripts/settings";
import { initSliders } from "./scripts/slider";
import { initTabs } from "./scripts/tabsBinding";
import { fillTracksLibrary } from "./scripts/tracksCreator";

window.addEventListener("DOMContentLoaded", async () => {
  await init();
});

async function init() {
  await loadCustomization();
  await updateLibrary();
  await initTabs();
  await resize();
  await initSliders();
  await updateTheme();

  await initPlayqueueControll();
  await initSettingsTab();
}

async function updateTheme() {
  window.addEventListener("storage", async (e) => {
    if (e.key == "updateTheme") {
      await loadCustomization();
    }
  })
}
