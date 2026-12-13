import { invoke } from "@tauri-apps/api/core";
import { MediaType } from "../bindings/MediaType";
import { PlayableResult } from "../bindings/PlayableResult";
import { Track } from "../bindings/Track";
import { pickFile } from "./filePicker";

const mediaPanel = (): string => `
  <div class="media-panel">
      <div id="media-panel-bottom">
          <button class="button" id="apply-media-panel"><h1>Apply</h1></button>
          <button class="button" id="cancel-media-panel"><h1>Cancel</h1></button>
      </div>
  </div>`;

async function spawnForTrack(uuid: string) {
  const html = `<div id="media-panel-main">
      <input type="text" id="track-edit-title" placeholder="title">
      <input type="text" id="track-edit-album" placeholder="album">
      <input type="text" id="track-edit-performer" placeholder="performer">
      <input type="text" id="track-edit-genre" placeholder="genre">
      <img class="cover album cover-in-library" id="track-edit-cover" src="">
  </div>`;
  const track = (
    await invoke<PlayableResult>("get_playable_by_id", {
      mediaType: "Track",
      id: uuid,
    })
  ).data as Track;
  const panel = await removeAndSpawnPanel();
  panel.insertAdjacentHTML("afterbegin", html);
  const title = panel.querySelector("#track-edit-title") as HTMLInputElement;
  title.value = track.title;
  const album = panel.querySelector("#track-edit-album") as HTMLInputElement;
  album.value = track.album;
  const performer = panel.querySelector("#track-edit-performer") as HTMLInputElement;
  performer.value = track.performer;
  const genre = panel.querySelector("#track-edit-genre") as HTMLInputElement;
  genre.value = track.genre;
  const coverUri: string = await invoke("get_track_cover", { id: uuid });
  const cover = panel.querySelector("#track-edit-cover") as HTMLImageElement;
  cover.src = coverUri;
  let newCoverPath: string | null = null;
  cover.addEventListener("click", async () => {
    const newCoverFile = await pickFile("Sellect new cover", ["png", "jpg", "jpeg"]);
    const newCoverUri = await invoke<string>("convert_cover", { coverPath: newCoverFile })
    cover.src = newCoverUri;
    newCoverPath = newCoverFile;
  });
  document.getElementById("apply-media-panel")!.addEventListener("click", async () => {
    console.log(newCoverPath);
    await invoke("edit_track", {
      uuid: uuid,
      title: title.value,
      album: album.value,
      performer: performer.value,
      genre: genre.value,
      pathToCover: newCoverPath
    });
  });
}

const forAlbum = (): string => `
  <div id="media-panel-main">
      <input type="text" id="track-edit-title" placeholder="title">
      <input type="text" id="track-edit-album" placeholder="album">
      <input type="text" id="track-edit-performer" placeholder="performer">
      <input type="text" id="track-edit-genre" placeholder="genre">
  </div>`;

const forPerformer = (): string => `
  <div id="media-panel-main">
      <input type="text" id="track-edit-title" placeholder="title">
      <input type="text" id="track-edit-album" placeholder="album">
      <input type="text" id="track-edit-performer" placeholder="performer">
      <input type="text" id="track-edit-genre" placeholder="genre">
  </div>`;

const forPlaylist = (): string => `
  <div id="media-panel-main">
      <input type="text" id="track-edit-title" placeholder="title">
      <input type="text" id="track-edit-album" placeholder="album">
      <input type="text" id="track-edit-performer" placeholder="performer">
      <input type="text" id="track-edit-genre" placeholder="genre">
  </div>`;

export async function editMediaOpen(uuid: string, mediaType: MediaType) {
  switch (mediaType) {
    case "Track":
      await spawnForTrack(uuid);
  }
}

async function removeAndSpawnPanel() {
  const panels = Array.from(document.getElementsByClassName("media-panel"));

  panels.forEach(panel => {
    panel.remove();
  })

  document.body.insertAdjacentHTML("beforeend", mediaPanel());
  const newPanel = Array.from(document.getElementsByClassName("media-panel"))[0];
  await enableClosing();
  return newPanel;
}

async function enableClosing() {
  const newPanel = Array.from(document.getElementsByClassName("media-panel"))[0];
  document.getElementById("apply-media-panel")?.addEventListener("click", () => {
    newPanel.remove();
  });
  document.getElementById("cancel-media-panel")?.addEventListener("click", () => {
    newPanel.remove();
  });
}
