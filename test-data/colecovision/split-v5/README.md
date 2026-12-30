# ColecoVision pre-split v5 observations

Captured before moving production source at revision 94564bea3. All ROM bytes
are an original synthetic guest; no commercial firmware or cartridge is used.
The guest paints patterned text, produces tone audio, reads both controllers
in joystick/keypad modes and acknowledges VDP NMI through a preserving handler.
Each state starts after 12,345 direct hardware steps, partway through a field.
The runtime time counter retains its accepted legacy value after debugger steps.
Three native field requests record time, every ARGB32 pixel, every f32 sample
and the complete final serialized state. Expectations must not be regenerated
from migrated code. The capture command creates an exclusive new directory.

The two `after.state` files were re-recorded when the frame interrupt moved
from /INT to /NMI and the joystick lines were put in the right order. The
guest runs with interrupts disabled, so its NMI handler had never run. Now it
does, and it reads "up" on bit 0. The starting states, video, audio and times
are still the original recordings.

They were re-recorded again for emu198x-ti-sn76489 0.1.3, which keeps only the
newest frame of the per-channel samples that nothing here takes. The recording
used the machine code from before the Z80 ran ahead, and those four lists are
the only bytes that changed.
