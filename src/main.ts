import { listen } from "@tauri-apps/api/event";
import { updateLibrary } from "./scripts/library";
import { sendNotify } from "./scripts/notify";
import { initPlayqueueControll } from "./scripts/playQueue";
import { resize } from "./scripts/resizeControll";
import { initSettingsTab, loadTheme, themeProcess } from "./scripts/settings";
import { initSliders } from "./scripts/slider";
import { initTabs } from "./scripts/tabsBinding";

window.addEventListener("DOMContentLoaded", async () => {
  await init();
});

async function init() {
  await listen("library-updated", async () => {
    sendNotify("The library has been updated");
  })
  await initTabs();
  await resize();
  await initSliders();
  await initPlayqueueControll();
  await initSettingsTab();
  await themeProcess();
  await loadTheme();
  await updateLibrary();
}
