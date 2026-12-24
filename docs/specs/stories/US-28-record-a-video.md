# US-28. Record a video

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Files and sharing

As a user, I want to record a watched run as a video, so that I can put it on YouTube or play it in a talk.

- Given **Record** is on, when I press **Watch**, then recording starts, the run waits for the lead-in pause, and the
  recording stops on its own after the end pause and offers a name made from the run.
- While recording, the **Record** button pulses, a border marks what is recorded, and pan, zoom, the settings panel and
  the video settings do not change. **Stop** saves the video at once; **Abort** throws it away.
- The video is an MP4 in the size, quality and frame rate I chose, with the maze never stretched or cut.
- On **Snake**, **Start** starts the recording and, after **Stop**, it ends once the snake has eaten the last food.
- On **Mouse**, **Start** starts the recording, and it ends after the speed run, or where the mouse gives up.
- Requirements: FR-FIL-8, FR-FIL-9, FR-SNK-10, FR-MMS-10.
