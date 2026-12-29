import { invoke } from "@tauri-apps/api/core";
import { PlayableResult } from "../bindings/PlayableResult";
import { Track } from "../bindings/Track";

export async function updateTrackPreview() {
  let currentTrackUuid = await invoke<string>("get_current_track_uuid");

  if (currentTrackUuid == null) return;

  let track = (
    await invoke<PlayableResult>("get_playable_by_id", {
      mediaType: "Track",
      id: currentTrackUuid,
    })
  ).data as Track;

  document.getElementById("prew-title")!.textContent = track.title;
  document.getElementById("prew-album")!.textContent = track.album;
  document.getElementById("prew-performer")!.textContent = track.performer;

  let trackCover: string = await invoke("get_track_cover", { id: currentTrackUuid });

  (document.getElementById("prew-cover")! as HTMLImageElement).src = trackCover;
}
