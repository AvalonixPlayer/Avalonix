import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

export async function createWindow(name: string) {
  new WebviewWindow("secondary-window", {
    url: "/" + name + ".html",
    title: name,
  });
}
