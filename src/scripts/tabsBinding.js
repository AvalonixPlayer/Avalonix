import { fillAlbumsLibrary } from "./albumsCreator";
import { fillPerformersLibrary } from "./performerCreator";
import { fillPlaylistsLibrary as fillPlaylistsLibrary } from "./playlistsCreator";
import { resetSearchMedia } from "./searchMedia";
import { fillTracksLibrary } from "./tracksCreator";
import { updateTrackPreview } from "./updateTrackPreview";

const sections = Array.from(
  document.getElementsByClassName("tab"),
);

const tabBinding = {
  "search-media-tab-button" : "media-search-tab",
  "tracks-tab-button": "tracks-list-tab",
  "albums-tab-button": "albums-list-tab",
  "performers-tab-button": "performers-list-tab",
  "playlists-tab-button": "playlists-list-tab",
  "queue-tab-button": "queue-list-tab",
  "settings-tab-button": "settings-tab",
  "customization-settings-button": "customization-settings-tab",
  "library-settings-button": "library-settings-tab",
  "audio-settings-button" : "audio-settings-tab",
  "track-preview-in-queue-control" : "preview-track"
};

export async function initTabs() {
  disable_all();

  Object.entries(tabBinding).forEach((tab, i) => {
    document.getElementById(tab[0])?.addEventListener("click", async () => {
      disable_all();
      Object.entries(tabBinding).forEach((x) => {
        document.getElementById(x[0]).style.setProperty("--last-pick", "0");
      })
      document.getElementById(tab[0]).style.setProperty("--last-pick", "1");
      sections.find((x) => x.id == tab[1]).style.display = "flex";
      if (i == 0) await resetSearchMedia();
      if (i == 1) await fillTracksLibrary();
      if (i == 2) await fillAlbumsLibrary();
      if (i == 3) await fillPerformersLibrary();
      if (i == 4) await fillPlaylistsLibrary();
      if (i == 10) await updateTrackPreview();
    });
  });
}

export async function openShowMediaTab() {
  disable_all();
  document.getElementById("media-show-tab").style.display = "flex";
}

function disable_all() {
  sections.forEach((section) => {
    section.style.display = "none";
  });
}
