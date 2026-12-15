# Keyboard shortcuts

These shortcuts are implemented in the current version of Purpily.

| Key | Action |
| --- | --- |
| `F11` | Toggle native fullscreen mode |
| `Esc` | Leave fullscreen if active; otherwise return from Settings to the Library; otherwise dismiss the inline notice |

Shortcut handling lives in `App::subscription` in `src/app.rs`. Keys are
matched on the modified key with key repeat ignored, so holding a shortcut does
not fire it repeatedly.
