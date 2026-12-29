import { invoke } from "@tauri-apps/api/core";
import { observeTracks, trackButtonTemplate } from "./tracksCreator";
import { MediaType } from "../bindings/MediaType";
import { PlayableResult } from "../bindings/PlayableResult";
import { Album } from "../bindings/Album";
import { Performer } from "../bindings/Performer";
import { Playlist } from "../bindings/Playlist";
import { Track } from "../bindings/Track";
import { albumSetTemplate, albumTemplate, observeAlbums } from "./albumsCreator";

export async function showMedia(source: MediaType, uuid: string) {
  let tracksIds = await getTracksIds(source, uuid);
  switch (source) {
    case "Album":
    let list = document.getElementById("media-show-result-albums");
    list!.innerHTML = "";
      await fillTracks(tracksIds!);
      break;
    case "Performer":
      {
        let list = document.getElementById("media-show-result-albums");
        list!.innerHTML = "";
        let albumsNamesWithId = await loadAlbums(tracksIds!);
        await fillTracks(tracksIds!);
        await fillAlbums( albumsNamesWithId);
      }
      break;
    case "Playlist":
      {
        let list = document.getElementById("media-show-result-albums");
        list!.innerHTML = "";
        let albumsNamesWithId = await loadAlbums(tracksIds!);
        await fillTracks(tracksIds!);
        await fillAlbums(albumsNamesWithId);
      }
      break;
  }

}

async function getTracksIds(source: MediaType, uuid: string) {
  let tracksSets;
  switch (source) {
    case "Track":
      break;
    case "Album":
      let album = (await invoke<PlayableResult>("get_playable_by_id", {
        mediaType: "Album",
        id: uuid
      })).data as Album;
      tracksSets = album.tracks_ids;
      break;
    case "Performer":
      let performer = (await invoke<PlayableResult>("get_playable_by_id", {
        mediaType: "Performer",
        id: uuid
      })).data as Performer;
      tracksSets = performer.tracks_ids;
      break;
    case "Playlist":
      let playlist = (await invoke<PlayableResult>("get_playable_by_id", {
        mediaType: "Playlist",
        id: uuid
      })).data as Playlist;
      tracksSets = playlist.tracks_ids;
      break;
  }
  return tracksSets;
}

async function fillTracks(tracksIds: string[]) {
  let tracksSets = tracksIds;

  let tracksList = document.getElementById("media-show-result-tracks");
  tracksList!.innerHTML = "";
  const observer = await observeTracks();

  const allIds = tracksSets ? Object.values(tracksSets).flat() : [];

  if (allIds.length > 0) {
    tracksList!.style.display = "flex";
  }

  allIds?.forEach(id => {
    let trackButton = trackButtonTemplate(id);

    tracksList!.insertAdjacentHTML("beforeend", trackButton);

    const lastInsertedElement = tracksList!.lastElementChild as HTMLElement;

    if (lastInsertedElement) {
      observer.observe(lastInsertedElement)
    }
  });
}

async function loadAlbums(tracksIds: string[]) {
  let every_albums_ids = await invoke<Record<string, string[]>>("get_playables_ids", {
    mediaType: "Album",
    sortBy: { SortAlbums: "ByName" },
    nameFilter: ""
  }).catch(() => console.error("Error while getting albums ids"));

  let albumsNames: Set<String> = new Set();

  let albumsNamesWithId: Record<string, string> = {};
  let flatAlbumsIds = Object.values(every_albums_ids!).flat();

  await Promise.all(
    tracksIds.map(async (track_uuid) => {
      let track = (
        await invoke<PlayableResult>("get_playable_by_id", {
          mediaType: "Track",
          id: track_uuid,
        })
      ).data as Track;

      albumsNames.add(track.album);
    }));

  await Promise.all(
    flatAlbumsIds.map(async (albumId) => {
      let album = (
        await invoke<PlayableResult>("get_playable_by_id", {
          mediaType: "Album",
          id: albumId,
        })
      ).data as Album;

      if (!Object.keys(albumsNamesWithId).includes(album.title) && Array.from(albumsNames).includes(album.title)) {
        albumsNamesWithId[album.title] = album.uuid;
      }
    }));
  return Object.values(albumsNamesWithId);
}

async function fillAlbums(albumsIds: string[]) {
  let list = document.getElementById("media-show-result-albums");
  list!.innerHTML = "";

  if (albumsIds.length) {
    list!.style.display = "flex";
  }

  let htmlSet = albumSetTemplate("Albums");

  list!.insertAdjacentHTML("beforeend", htmlSet);

  let albumsList = (list?.lastElementChild as HTMLElement).querySelector("div");

  let observer = await observeAlbums();

  albumsIds.forEach((albumId) => {
    let album = albumTemplate(albumId);
    albumsList!.insertAdjacentHTML("beforeend", album);

    const lastInsertedElement = albumsList!.lastElementChild as HTMLElement;

    observer.observe(lastInsertedElement);
  });
}
