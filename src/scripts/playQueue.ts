import { invoke } from "@tauri-apps/api/core";
import { MediaType } from "../bindings/MediaType";
import { listen } from "@tauri-apps/api/event";
import { PlayableResult } from "../bindings/PlayableResult";
import { Track } from "../bindings/Track";
import { updateSlider } from "./slider";
import { trackButtonTemplate } from "./tracksCreator";
import { ContextMenu } from "./contextMenu";

export async function addMediaToQueue(mediaType: MediaType, mediaUuid: string) {
  await invoke("add_media_to_queue", { mediaType: mediaType, id: mediaUuid });
  await fillQueue();
}

export async function setMediaToQueue(mediaType: MediaType, mediaUuid: string) {
  await invoke("clear_queue");
  await invoke("add_media_to_queue", { mediaType: mediaType, id: mediaUuid });
  await fillQueue();
}

export async function startTrack(uuid: String) {
  await invoke("start_track_in_queue_by_id", { id: uuid });
}

export async function removeTrack(uuid: String) {
  await invoke("remove_track_from_queue_by_id", { id: uuid });
}

export async function initPlayqueueControll() {
  await updatePlayqueueTrackPreview();
  await fillQueue();
  await initControllTrackTime();
  await initControllQueueButtons();
  await initOtherPlaybackControlls();
}

async function initOtherPlaybackControlls() {
  let shuffleButton = document.getElementById("shuffle-button");

  await updateShuffleButton(await invoke("get_shuffle_state"));

  shuffleButton?.addEventListener("click", async () => {
    let shuffle: boolean = await invoke("switch_shuffle");
    await updateShuffleButton(shuffle);
  })

  async function updateShuffleButton(shuffle: boolean) {
    let shuffleButton = document.getElementById("shuffle-button");
    if (shuffle == true) {
      shuffleButton!.querySelector("img")!.src = "/shuffle.png";
    }
    else
    {
      shuffleButton!.querySelector("img")!.src = "/not_shuffle.png";
    }
  }

  let volumeButton = document.getElementById("volume-button");
  let volumeSlider = document.getElementById("volume-slider") as HTMLInputElement;

  await updateVolume();

  volumeSlider.addEventListener("change", async () => {
    await invoke<Number>("set_volume", { volume: Number.parseFloat(volumeSlider.value)});
  });

  await listen("volume-changed", async () => {
    await updateVolume();
  });

  async function updateVolume() {
    volumeSlider.value = (await invoke<number>("get_volume") * 100).toString();
    updateSlider(volumeSlider);
  }

  volumeButton!.addEventListener("click", async () => {
    const volume = await invoke<Number>("get_volume");
    if (volume == 0) {
      await invoke<Number>("set_volume", { volume: 100 });
    }
    else {
      await invoke<Number>("set_volume", { volume: 0 });
    }
  });
}

async function initControllQueueButtons() {
  document.getElementById("previous-track-button")?.addEventListener("click", async () => {
    await invoke("previous_track");
  })

  document.getElementById("next-track-button")?.addEventListener("click", async () => {
    await invoke("next_track");
  })

  document.getElementById("pause-track-button")?.addEventListener("click", async () => {
    await invoke("switch_media_player_state");
    await updatePauseButton();
  })

  await updatePauseButton();

  let pauseBtn = document.getElementById("pause-track-button")!;
  await listen("cur-track-changed", async () =>
  {
      if ((await invoke<boolean>("get_media_player_state")) == false)
        pauseBtn.querySelector("img")!.src = "/pause.png";
      else {
        pauseBtn.querySelector("img")!.src = "/play.png";
      }
      await updatePlayqueueTrackPreview();
    });
  await listen("queue-updated", async () => {
    await fillQueue();
  })
}

async function updatePauseButton() {
  let paused = await invoke<boolean>("get_media_player_state");

  if (paused) {
    (document.getElementById("pause-track-button")?.querySelector("img") as HTMLImageElement).src = "/play.png";
  }
  else {
    (document.getElementById("pause-track-button")?.querySelector("img") as HTMLImageElement).src = "/pause.png";
  }
}

async function initControllTrackTime() {
  let slider = document.getElementById("track-time-slider") as HTMLInputElement;

  let playedTime = document.getElementById("played-time") as Element;
  let leftTime = document.getElementById("left-time") as Element;

  let userSelecting = false;

  slider.addEventListener("pointerdown", async() => {
    userSelecting = true;
    let curent_state = await invoke<boolean>("get_media_player_state");
    if (!curent_state) await invoke("switch_media_player_state");
    await updatePauseButton();
  });

  slider.addEventListener("pointerup", async () => {
    userSelecting = false;
    let value = slider.value;
    await invoke("try_seek", { pos: Number.parseInt(value) });
    await invoke("switch_media_player_state");
    await updatePauseButton();
  });

  setInterval(async () => {
    if (!userSelecting) {
      let track_time = await invoke<number>("get_current_media_player_pos");
      let track_max = await invoke<number>("get_media_player_end_pos");
      slider.value = track_time.toString();
      slider.max = track_max.toString();
      updateSlider(slider);
    }

    playedTime.textContent = toMMSS(Number.parseInt(slider.value));
    leftTime.textContent = toMMSS(Number.parseInt(slider.max) - Number.parseInt(slider.value));
  }, 100)

  function toMMSS(secs: number) {
    var minutes = Math.floor(secs / 60).toString();
    var seconds = (secs - (Math.floor(secs / 60) * 60)).toString();

    if (minutes.length < 2) minutes = "0" + minutes;
    if (seconds.length < 2) seconds = "0" + seconds;
    return minutes+':'+seconds;
  }
}

async function updatePlayqueueTrackPreview() {
  try {
    let currentTrackUuid = await invoke<string>("get_current_track_uuid");

    if (currentTrackUuid == null) return;

    let track = (
      await invoke<PlayableResult>("get_playable_by_id", {
        mediaType: "Track",
        id: currentTrackUuid,
      })
    ).data as Track;

    let trackPreviewInControll = document.getElementById("track-preview-in-queue-control");

    let trackPreviewInControllName = trackPreviewInControll?.querySelector("h4") as Element;
    let trackPreviewInControllPerformer = trackPreviewInControll?.querySelector("h5") as Element;
    let trackPreviewInControllCover = trackPreviewInControll?.querySelector("img") as HTMLImageElement;

    let trackCover: string = await invoke("get_track_cover", { id: currentTrackUuid });

    trackPreviewInControllName.textContent = track.title;
    trackPreviewInControllPerformer.textContent = track.performer;

    trackPreviewInControllCover.classList.remove('broken-cover');
    trackPreviewInControllCover.src = trackCover;
    trackPreviewInControllCover.onerror = () => { trackPreviewInControllCover.classList.add('broken-cover'); };

    trackPreviewInControllCover.animate([
      { opacity: 0},
      { opacity: 1}
    ], {
      duration: 1400,
      easing: 'ease',
      fill: 'forwards'
    });
  }
catch {}
}

async function fillQueue() {
  let everyTracksIds = await invoke<string[]>("get_queue_tracks_ids", {shuffle: await invoke("get_shuffle_state")});

  let tracksList = document.getElementById("queue-list");
  tracksList!.innerHTML = "";

  const observer = new IntersectionObserver(
    (enteries, observer) => {
      enteries.forEach(async (entry) => {
        if (entry.isIntersecting) {
          const element = entry.target as HTMLElement;
          let uuid = element.getAttribute("data-uuid");
          let track = (
            await invoke<PlayableResult>("get_playable_by_id", {
              mediaType: "Track",
              id: uuid,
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
            await menu.spawnForTrackInQueue(uuid!);
          });

          element.addEventListener("click", async () => {
            console.log(uuid!);
            await startTrack(uuid!);
          });

          let trackCover: string = await invoke("get_track_cover", { id: uuid });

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


  const allIds = everyTracksIds ? Object.values(everyTracksIds).flat() : [];

  allIds?.forEach(id => {
    let trackButton = trackButtonTemplate(id);

    tracksList!.insertAdjacentHTML("beforeend", trackButton);

    const lastInsertedElement = tracksList!.lastElementChild as HTMLElement;

    if (lastInsertedElement) {
      lastInsertedElement.draggable = true;
      observer.observe(lastInsertedElement)
    }
  });

  let dragElementIndex = 0;
  let swapIndex = 0;
  let tracksArray = Array.from(tracksList!.children);

  tracksList?.addEventListener("dragstart", (evt) => {
    const target = (evt.target as HTMLElement);
    dragElementIndex = tracksArray.indexOf(target);
    target.classList.add("drag");
  });

  tracksList?.addEventListener("dragend", async (evt) => {
    (evt.target as HTMLElement).classList.remove("drag");

    let everyCurrent = Object.values(tracksList.getElementsByClassName("drag-drop-cur")).flat();

    everyCurrent?.forEach((c) => {
      c.classList.remove("drag-drop-cur");
    })

    if (dragElementIndex == -1 || swapIndex == -1) {
      return;
    }

    let draging = tracksList?.children[dragElementIndex] as HTMLElement;
    let swap = tracksList?.children[swapIndex] as HTMLElement;

    if (draging === swap) {
      return;
    }

    await invoke("swap_tracks", { selectedTrackIndex: dragElementIndex, swapTrackIndex: swapIndex });
  });

  tracksList?.addEventListener("dragover", (evt) => {
    evt.preventDefault();

    const activeElement = tracksList.querySelector(`.drag`) as HTMLElement;

    let everyCurrent = Object.values(tracksList.getElementsByClassName("drag-drop-cur")).flat();

    everyCurrent?.forEach((c) => {
      c.classList.remove("drag-drop-cur");
    })

    const currentElement = (evt.target as HTMLElement).closest("[draggable=true]");
    currentElement?.classList.add("drag-drop-cur");

    const isMoveable = activeElement !== currentElement;

    if (!isMoveable) {
      swapIndex = -1;
        return;
    }

    swapIndex = tracksArray.indexOf(currentElement!);
  });
}
