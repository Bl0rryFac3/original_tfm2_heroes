# Maiden Ghost Possession 1.1

The movement slot uses the owner’s nine 38 × 45 pixel frames, padded into the existing 72-pixel cells without resampling. The sheet stays centered while the game moves the entity.

| Event | Timing and effect |
| --- | --- |
| Entry | At contact, the host gains the visible Maiden and tether. Maiden becomes untargetable and follows the host’s position. |
| Steering | The host moves toward its nearest eligible teammate for the first 180 ticks, then resumes its regular combat inputs. |
| Strike | From tick 30, the first eligible teammate within 28 units can take one physical skill hit for half of the host’s current Attack, credited to Maiden. |
| Fear | From tick 60, a teammate within 38 units triggers a 24-tick warning on the moving host. At the end of the warning, Maiden applies one 60-tick Fear to the closest eligible teammate still in range. |
| Release | Attachment ends at 600 ticks or earlier if the host dies or the link breaks. The tether disappears, a ghost silhouette peels away, and Maiden returns at a safe point. |

The Fear uses its own cast state. Presence Behind retains its existing targeting and cooldown. The host can carry only one Maiden at a time.

## In-game verification

Tests ran in the Windows TFM2 0.8.0 client under Wine. The diagnostic build logged the matching host and Maiden positions, action timing, real CC, and the engine’s damage callback. The candidate ZIP contains the normal DLL.

| 5v5 cast | Observed result |
| --- | --- |
| Blue, natural cast | One strike at 84 raw physical damage from 169 host Attack. The damage callback credited 44 to Maiden after mitigation. Fear lasted 60 ticks. Steering cleared at 180 ticks while the attachment remained. At tick 600 the tether cleared. The host was near its base at release, and Maiden returned to her cast origin when no safe adjacent landing was available. |
| Red, natural cast | One strike at 59 raw physical damage from 119 host Attack, credited to Maiden. The host-centered warning led to one 60-tick Fear. The cast released at 600 ticks, and Presence Behind landed 14 ticks later. |
| Red, controlled host death | The fixture killed the moving host during the attachment. The link and steering were cleared and the release fired on the host’s death tick. |

The red-side screen capture shows the original Maiden sprite sitting above the host’s violet tether during movement. The clip uses the normal-speed match viewer. Audio playback was outside this capture.

[Selected combat trace](evidence/possession-1.1-match.txt)
