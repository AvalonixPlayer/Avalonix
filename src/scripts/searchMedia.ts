import { invoke } from "@tauri-apps/api/core";
import { observeTracks, trackButtonTemplate } from "./tracksCreator";
import { albumSetTemplate, albumTemplate, observeAlbums } from "./albumsCreator";
import { observePerformers, performerButtonTemplate } from "./performerCreator";
import { observePlaylists, playlistTemplate } from "./playlistsCreator";

export async function resetSearchMedia() {
  const searchField = document.getElementById("media-search-field") as HTMLInputElement;
  searchField.value = "";
  clearAll();

  searchField.addEventListener("change", async() => {
    console.log(searchField.value);

    clearAll();

    if (searchField.value.length != 0) {
      await fillTracks(searchField.value);
      await fillAlbums(searchField.value);
      await fillPerformers(searchField.value);
      await fillPlaylists(searchField.value);
    }
  });
}

function clearAll() {
  const tracks = document.getElementById("search-result-tracks");
  const albums = document.getElementById("search-result-albums");
  const performers = document.getElementById("search-result-performers");
  const playlists = document.getElementById("search-result-playlists");

  tracks!.innerHTML = "";
  albums!.innerHTML = "";
  performers!.innerHTML = "";
  playlists!.innerHTML = "";

  tracks!.style.display = "none";
  albums!.style.display = "none";
  performers!.style.display = "none";
  playlists!.style.display = "none";
}

async function fillTracks(request: String) {
  let tracksSets = await invoke<Record<string, string[]>>("get_playables_ids", {
    mediaType: "Track",
    sortBy: { SortTracks: "ByName" },
    nameFilter: request
  }).catch(() => console.error("Error while getting tracks in library ids"));

  let tracksList = document.getElementById("search-result-tracks");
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

async function fillAlbums(request: String) {
  let albums_ids = await invoke<Record<string, string[]>>("get_playables_ids", {
    mediaType: "Album",
    sortBy: { SortAlbums: "ByName" },
    nameFilter: request
  }).catch(() => console.error("Error while getting albums ids"));


  let list = document.getElementById("search-result-albums");
  list!.innerHTML = "";

  if (Object.keys(albums_ids!).length) {
    list!.style.display = "flex";
  }

  for (let i = 0; i < Object.keys(albums_ids!).length; i++) {
    let key = Object.keys(albums_ids!)[i];
    let htmlSet = albumSetTemplate(key);

    list!.insertAdjacentHTML("beforeend", htmlSet);

    let albumsList = (list?.lastElementChild as HTMLElement).querySelector("div");

    let observer = await observeAlbums();

    albums_ids![key]!.forEach((id) => {
      let album = albumTemplate(id);
      albumsList!.insertAdjacentHTML("beforeend", album);

      const lastInsertedElement = albumsList!.lastElementChild as HTMLElement;

      observer.observe(lastInsertedElement);
    });
  }
}

async function fillPerformers(request: String) {
  let performersSets = await invoke<Record<string, string[]>>("get_playables_ids", {
    mediaType: "Performer",
    sortBy: { SortPerformers: "ByName" },
    nameFilter: request
  }).catch(() => console.error("Error while getting performers in library ids"));

  let performers = document.getElementById("search-result-performers");
  performers!.innerHTML = "";

  const allIds = performersSets ? Object.values(performersSets).flat() : [];

  if (allIds.length > 0) {
    performers!.style.display = "flex";
  }

  let observer = await observePerformers();

  allIds?.forEach(id => {
    let trackButton = performerButtonTemplate(id);

    performers!.insertAdjacentHTML("beforeend", trackButton);

    const lastInsertedElement = performers!.lastElementChild as HTMLElement;

    if (lastInsertedElement) {
      observer.observe(lastInsertedElement)
    }
  });
}

async function fillPlaylists(request: String) {
  let playlistsSet = await invoke<Record<string, string[]>>("get_playables_ids", {
    mediaType: "Playlist",
    sortBy: { SortPerformers: "ByName" },
    nameFilter: request
  }).catch(() => console.error("Error while getting playlists in library ids"));

  let playlists = document.getElementById("search-result-playlists");
  playlists!.innerHTML = "";

  const allIds = playlistsSet ? Object.values(playlistsSet).flat() : [];

  if (allIds.length > 0) {
    playlists!.style.display = "flex";
  }

  const observer = await observePlaylists();

  allIds?.forEach(id => {
    let playlistButton = playlistTemplate(id);

    playlists!.insertAdjacentHTML("beforeend", playlistButton);

    const lastInsertedElement = playlists!.lastElementChild as HTMLElement;

    if (lastInsertedElement) {
      observer.observe(lastInsertedElement)
    }
  });
}
