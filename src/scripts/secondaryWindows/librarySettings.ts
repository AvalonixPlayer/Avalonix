import { invoke } from "@tauri-apps/api/core";
import { pickDir } from "../filePicker";
import { loadTheme, themeProcess } from "../settings";

window.addEventListener("DOMContentLoaded", async () => {
  await init();
});

export async function initLibrarySettings() {
  await themeProcess();
  await loadTheme();
  await fillPaths();
}

async function fillPaths() {
  const list = document.getElementById("library-paths") as HTMLSelectElement;
  const sellectFolder = document.getElementById("sellect-folder");
  const updateLibrary = document.getElementById("update-library");
  const removeButton = document.getElementById("remove-folder-from-lib") as HTMLElement;

  await fillList();

  sellectFolder?.addEventListener("click", async () => {
    const dir = await pickDir();
    if (dir != null) {
      await invoke("add_path_to_lib", { path: dir });
      await fillList();
    };
  });

  updateLibrary!.addEventListener("click", async () => {
    await invoke("update_library");
  });

  removeButton.addEventListener("click", async () => {
    console.log(list.value);
    await invoke("remove_path_from_lib", { path: list.value });
    await fillList();
  })

  async function fillList() {
    const paths = await invoke<string[]>("get_library_paths");
    list.innerHTML = "";
    paths.forEach((path) => {
      const option = document.createElement('option') as HTMLOptionElement;
      option.value = path;
      const text = document.createElement('h4') as HTMLElement;
      text.textContent = path;

      option.appendChild(text);
      list.append(option);
    });
  }
}
