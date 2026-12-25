import { invoke } from "@tauri-apps/api/core";
import { MediaType } from "../bindings/MediaType";
import { PlayableResult } from "../bindings/PlayableResult";
import { Track } from "../bindings/Track";
import { pickFile } from "./filePicker";
import { Album } from "../bindings/Album";
import { Performer } from "../bindings/Performer";
import { Playlist } from "../bindings/Playlist";
import { startTrack } from "./playQueue";
import { ContextMenu } from "./contextMenu";
import { trackButtonTemplate } from "./tracksCreator";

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
      <img class="track-banner" id="track-edit-banner" src="">
      <h4 id="track-path"></h4>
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
  const path = panel.querySelector("#track-path") as HTMLElement;
  path.textContent = track.path;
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
  const bannerUri: string = await invoke("get_track_banner", { id: uuid });
  let newBannerPath: string | null = null;
  const banner = panel.querySelector("#track-edit-banner") as HTMLImageElement;
  banner.src = bannerUri;
  banner.addEventListener("click", async () => {
    const newBannerFile = await pickFile("Sellect new cover", ["png", "jpg", "jpeg"]);
    const newCoverUri = await invoke<string>("convert_cover", { coverPath: newBannerFile })
    banner.src = newCoverUri;
    newBannerPath = newBannerFile;
  });
  document.getElementById("apply-media-panel")!.addEventListener("click", async () => {
    console.log(newCoverPath);
    await invoke("edit_track", {
      uuid: uuid,
      title: title.value,
      album: album.value,
      performer: performer.value,
      genre: genre.value,
      pathToCover: newCoverPath,
      pathToBanner: newBannerPath,
    });
  });
}

async function spawnForAlbum(uuid: string) {
  const html = `<div id="media-panel-main">
      <input type="text" id="album-edit-title" placeholder="title">
      <input type="text" id="album-edit-performer" placeholder="album">
  </div>`;

  const album = (
    await invoke<PlayableResult>("get_playable_by_id", {
      mediaType: "Album",
      id: uuid,
    })
  ).data as Album;


  const panel = await removeAndSpawnPanel();
  panel.insertAdjacentHTML("afterbegin", html);
  const title = panel.querySelector("#album-edit-title") as HTMLInputElement;
  title.value = album.title;
  const performer = panel.querySelector("#album-edit-performer") as HTMLInputElement;
  performer.value = album.performer;
  document.getElementById("apply-media-panel")!.addEventListener("click", async () => {
    await invoke("edit_album", {
      uuid: uuid,
      title: title.value,
      performer: performer.value,
    });
  });
}

async function spawnForPerformer(uuid: string) {
  const html = `<div id="media-panel-main">
      <input type="text" id="performer-edit-title" placeholder="title">
  </div>`;

  const performer = (
    await invoke<PlayableResult>("get_playable_by_id", {
      mediaType: "Performer",
      id: uuid,
    })
  ).data as Performer;


  const panel = await removeAndSpawnPanel();
  panel.insertAdjacentHTML("afterbegin", html);
  const title = panel.querySelector("#performer-edit-title") as HTMLInputElement;
  title.value = performer.title;
  document.getElementById("apply-media-panel")!.addEventListener("click", async () => {
    await invoke("edit_performer", {
      uuid: uuid,
      title: title.value,
    });
  });
}

async function spawnForPlaylist(uuid: string) {
  const html = `<div id="media-panel-main">
      <input type="text" id="playlist-edit-title" placeholder="title">
      <div class="playable-list edit-playlist-tracks-list" id="edit-playlist-tracks-list"></div>
  </div>`;

  const playlist = (
    await invoke<PlayableResult>("get_playable_by_id", {
      mediaType: "Playlist",
      id: uuid,
    })
  ).data as Playlist;


  const panel = await removeAndSpawnPanel();
  panel.insertAdjacentHTML("afterbegin", html);
  const title = panel.querySelector("#playlist-edit-title") as HTMLInputElement;
  title.value = playlist.title;
  const tracksList = panel.querySelector("#edit-playlist-tracks-list") as HTMLElement;

  const observer = new IntersectionObserver(
    (enteries, observer) => {
      enteries.forEach(async (entry) => {
        if (entry.isIntersecting) {
          const element = entry.target as HTMLElement;
          let trackUuid = element.getAttribute("data-uuid");
          let track = (
            await invoke<PlayableResult>("get_playable_by_id", {
              mediaType: "Track",
              id: trackUuid,
            })
          ).data as Track;

          let trackTitle = element.querySelector(".track-title")!;
          trackTitle.textContent = track.title;
          let trackPerformer = element.querySelector(".track-performer")!;
          trackPerformer.textContent = track.performer;
          let trackGenre = element.querySelector(".track-genre")!;
          trackGenre.textContent = track.genre;

          element.addEventListener("contextmenu", async (e) => {
            const pos = [e.pageX,e.pageY];
            let menu = new ContextMenu(pos[0], pos[1]);
            await menu.spawnForTrackInPlaylistEdit(trackUuid!, uuid, element);
          });

          element.addEventListener("click", async () => {
            await startTrack(trackUuid!);
          });

          let trackCover: string = await invoke("get_track_cover", { id: trackUuid });

          let trackCoverElement = element.querySelector("img") as HTMLImageElement;

          trackCoverElement.animate([
            { opacity: 0, transform: 'translateX(-20px)'},
            { opacity: 1, transform: 'translateX(0)'}
          ], {
            duration: 1400,
            easing: 'ease',
            fill: 'forwards'
          });

          trackCoverElement.src = trackCover;

          trackCoverElement.onerror = () => { trackCoverElement.classList.add('broken-cover'); };

          observer.unobserve(element);
        }
      });
    },
    {
      threshold: 0.1,
    },

  );

  const allIds = playlist.tracks_ids;

  allIds?.forEach(id => {
    let trackButton = trackButtonTemplate(id);

    tracksList!.insertAdjacentHTML("beforeend", trackButton);

    const lastInsertedElement = tracksList!.lastElementChild as HTMLElement;

    if (lastInsertedElement) {
      observer.observe(lastInsertedElement);
    }
  });


  document.getElementById("apply-media-panel")!.addEventListener("click", async () => {});
}

export async function editMediaOpen(uuid: string, mediaType: MediaType) {
  switch (mediaType) {
    case "Track":
      await spawnForTrack(uuid);
      break;
    case "Album":
      await spawnForAlbum(uuid);
      break;
    case "Performer":
      await spawnForPerformer(uuid);
      break;
    case "Playlist":
      await spawnForPlaylist(uuid);
      break;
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
