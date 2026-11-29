import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

export async function createWindow(name: string) {
  const secondWindow = new WebviewWindow("secondary-window", {
    url: "/" + name + ".html",
    title: name,
  });
}
