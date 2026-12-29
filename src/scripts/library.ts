import { invoke } from "@tauri-apps/api/core";
import { sendNotify } from "./notify";

export async function updateLibrary() {
  sendNotify("The library updating");
  await invoke("update_library");
}
