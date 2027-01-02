# Omni Terminal

## 0.4.9

### Patch Changes

- [#104](https://github.com/omnidotdev/terminal/pull/104) [`6f9748b`](https://github.com/omnidotdev/terminal/commit/6f9748b24c3a94daf389ff11c7f051bf628f7cc0) Thanks [@coopbri](https://github.com/coopbri)! - Updated the libraries the terminal is built on to versions with known security problems fixed.

## 0.4.8

### Patch Changes

- [#102](https://github.com/omnidotdev/terminal/pull/102) [`a8fecbb`](https://github.com/omnidotdev/terminal/commit/a8fecbb2a1690e7c63fef91916ace46cfc1273c8) Thanks [@coopbri](https://github.com/coopbri)! - Images in the terminal now start on their own line instead of covering the command above, and no longer leave a large gap below when `line-height` is raised.

## 0.4.7

### Patch Changes

- [#97](https://github.com/omnidotdev/terminal/pull/97) [`7351c41`](https://github.com/omnidotdev/terminal/commit/7351c4160943095c012eacb1ba489bbac6ba02c5) Thanks [@coopbri](https://github.com/coopbri)! - Turning on a filter no longer crashes the terminal, and changing filters in the config takes effect right away. The built-in CRT filter now has visible glow, scanlines, brighter colors, and a curved screen, with clicks landing on the text under the pointer.

- [#101](https://github.com/omnidotdev/terminal/pull/101) [`e900332`](https://github.com/omnidotdev/terminal/commit/e90033286e7c6cae94e3b963286d51250cc934f9) Thanks [@coopbri](https://github.com/coopbri)! - Two new filters show the terminal side by side in 3D: `stereo` for headsets and 3D displays, and `vr` for phone-style viewers with simple lenses. They replace `fubax_vr`.

## 0.4.6

### Patch Changes

- [#87](https://github.com/omnidotdev/terminal/pull/87) [`1ccd692`](https://github.com/omnidotdev/terminal/commit/1ccd6920af5a270334f763afd69057e0ba025b05) Thanks [@coopbri](https://github.com/coopbri)! - Fix new tabs re-running the command a window was launched with. Starting Omni Terminal with `-e <command>` replaced the configured shell for the whole process, so every new tab, split, and window ran that command again instead of opening a shell prompt. The command now runs once, in the first tab of the first window, and everything opened after it starts your configured shell.

## 0.4.5

### Patch Changes

- [#76](https://github.com/omnidotdev/terminal/pull/76) [`cc68277`](https://github.com/omnidotdev/terminal/commit/cc68277925e95774906683798283d9a2c285d90b) Thanks [@coopbri](https://github.com/coopbri)! - Fix a crash when hovering a URL on a line that also contains multi-byte characters while the hint modifier (Alt on Linux) is held. The regex-based hyperlink hint matched URLs by byte offset into the extracted line text but indexed the grid by column, so any multi-byte character on the line (emoji, CJK, or powerline/nerd-font prompt glyphs) pushed the offset past the real column and panicked with an out-of-bounds grid index, taking down the window. Regex match offsets are now converted from byte offsets to column indices in both the hover highlight path and the hint-mode match collection, so the reported columns always stay within the grid.

## 0.4.4

### Patch Changes

- [#72](https://github.com/omnidotdev/terminal/pull/72) [`77c5851`](https://github.com/omnidotdev/terminal/commit/77c585153a472f42af619ac28afcdc74dac8f869) Thanks [@coopbri](https://github.com/coopbri)! - Fix terminal query replies leaking into the wrong tab. A program's reply to a terminal query was written to whichever tab was focused rather than to the terminal that issued the query, so running a program in one tab could dump bytes such as "OmniTerminal 0.4.3", the keyboard-mode report, and the device-attributes report into another tab's prompt. Every reply now carries the originating route id and is delivered to that terminal's PTY, including when the tab is in the background. This covers Primary and Secondary Device Attributes, XTVERSION, Kitty keyboard mode, device-status and mode reports, color (OSC) queries, text-area size reports, and OSC 52 clipboard paste-back.

## 0.4.3

### Patch Changes

- [#70](https://github.com/omnidotdev/terminal/pull/70) [`1ee0c46`](https://github.com/omnidotdev/terminal/commit/1ee0c461caa6cd81bdd46786ab97e46c3f5a1eda) Thanks [@coopbri](https://github.com/coopbri)! - Fix Backspace clearing the whole name when renaming a tab. The rename field opens with the existing name selected so typing replaces it, but the selection is not drawn, so Backspace wiping everything was confusing. Backspace now drops the selection and deletes a single character; typing or pasting still replaces the name, and Ctrl+U still clears it.

## 0.4.2

### Patch Changes

- [`6dee3b7`](https://github.com/omnidotdev/terminal/commit/6dee3b76de9c745ded9c853d491d35d8f46a5cd6) Thanks [@coopbri](https://github.com/coopbri)! - Add a Reset Terminal action to recover from a crashed or killed program that left mouse tracking, bracketed paste, or the alternate screen enabled (for example, escape sequences printing on mouse movement at the shell prompt). It clears those modes without touching scrollback or vi mode, is bound to Cmd+Shift+R on macOS and Ctrl+Alt+R elsewhere, and is configurable via the "resetterminal" keybinding action.

## 0.4.1

### Patch Changes

- [#67](https://github.com/omnidotdev/terminal/pull/67) [`2656a88`](https://github.com/omnidotdev/terminal/commit/2656a885ba027029a83e0a3611995737838fa599) Thanks [@coopbri](https://github.com/coopbri)! - Fix wide characters (emoji, CJK) in the WASM terminal. They previously advanced the cursor by only one column, desyncing the grid from the shell and mangling the prompt when an emoji was pasted or echoed. Wide characters now occupy two columns (a leading cell plus a spacer), the renderer sizes them correctly and skips the spacer, and selection copy skips it too.

## 0.4.0

### Minor Changes

- [#65](https://github.com/omnidotdev/terminal/pull/65) [`794348a`](https://github.com/omnidotdev/terminal/commit/794348acbdf1fb8af1ee81d1824bb4f88c9036d9) Thanks [@coopbri](https://github.com/coopbri)! - Improve tab renaming and titles across both frontends. Tab names now derive from the shell's reported title (OSC 0/1/2) with the tab number rendered as a separate, dimmed element instead of baked into the name, and a manual rename pins the title until cleared. Titles update immediately when the shell changes them rather than on a slow poll. Renaming supports clipboard paste and readline-style editing (Ctrl+U/K/W/A/E, arrows, Home/End) via a shared editor. The WASM frontend gains inline rename (double-click, Ctrl+Shift+L, right-click) with the tab title updating live from the shell; the native frontend gains paste and readline editing in its rename prompt (with a visible caret) plus double-click to rename.

## 0.3.2

### Patch Changes

- [#59](https://github.com/omnidotdev/terminal/pull/59) [`c12a597`](https://github.com/omnidotdev/terminal/commit/c12a597b072f7853a510e161d82674630ecf3059) Thanks [@coopbri](https://github.com/coopbri)! - Repaint the active tab after a resize so the terminal is not left blank after a hidden-then-shown transition (e.g. an embedding page switching tabs away and back), and disable `wasm-opt` in the production build because `wasm-opt -O` (Binaryen v123) produced a module that validated but rendered blank at runtime for the wgpu path.

## 0.3.1

### Patch Changes

- [#55](https://github.com/omnidotdev/terminal/pull/55) [`244df53`](https://github.com/omnidotdev/terminal/commit/244df53e59f206f2b2e9f503a645fc89afaf1dc8) Thanks [@coopbri](https://github.com/coopbri)! - Fix long tab names overflowing into the next tab. Labels are now truncated to the tab's measured pixel width (rather than a fixed character count) and ellipsized, and the numeric prefix is counted against the same budget so it can no longer push the name past the tab edge.

  Every tab now shows a numeric prefix, including the active one, so prefix widths are uniform across the tab bar. The active tab is distinguished by its color and highlight underline rather than a separate marker glyph.

## 0.3.0

### Minor Changes

- [#51](https://github.com/omnidotdev/terminal/pull/51) [`f0e9b41`](https://github.com/omnidotdev/terminal/commit/f0e9b4158d17da3f890533c5b0d996160cc7cd63) Thanks [@coopbri](https://github.com/coopbri)! - Add custom tab labels. Press `Ctrl+Shift+L` (`Cmd+Shift+L` on macOS) or bind the new `renametab` action to open a prompt and give the current tab a human-readable name. A custom label overrides the auto-derived title template and is not overwritten by process, working-directory, or OSC title changes. Committing an empty value clears the label and reverts the tab to its automatic title.

  In the `TopTab`/`BottomTab` navigation modes, labeling a single tab reveals the tab bar so the name is visible in-window even with `hide-if-single` enabled; clearing the label hides it again. Tab-name rendering is now truncated by character rather than byte to avoid panicking on multibyte (unicode) names.

  Labels are per-pane: `renameTab` names the focused pane. The focused pane's label drives the tab title, and in a split each labeled pane reserves a one-line title strip at its top showing the name, so every pane name is visible at once without overlapping content.

## 0.2.4

### Patch Changes

- [`3c389ee`](https://github.com/omnidotdev/terminal/commit/3c389ee693e8576e79627262280445203b0391f2) Thanks [@coopbri](https://github.com/coopbri)! - fix(renderer): uniform opacity and background color for TUI programs

  - Add dedicated replace-blend GPU pipeline for background rects to prevent alpha accumulation when drawing semi-transparent backgrounds over a semi-transparent clear color
  - Track background vertices separately in the compositor so cell backgrounds render with correct opacity
  - Force full damage on all contexts when opacity changes via keybinding so all cells re-render
  - Preserve current opacity when changing background color via OSC 11
  - Process background state changes before cell rendering so cells use the updated default background reference
  - Treat cells matching the original theme background as "default" so TUI programs that set explicit backgrounds still track OSC 11 background changes

## 0.2.3

### Patch Changes

- [`9ff8651`](https://github.com/omnidotdev/terminal/commit/9ff8651a580c45bdab1414292d541d5a4482df72) Thanks [@coopbri](https://github.com/coopbri)! - fix(wasm): mobile browser support for remote terminal access

  - Fix terminal text wrapping at wrong column on high-DPI devices by removing DPR double-counting in cell dimension calculation
  - Fix Android virtual keyboard not appearing by adding touchend focus handler and forwarding textarea input events to the PTY
  - Fix iOS rendering by gracefully handling sugarloaf font warnings instead of discarding the working GPU instance
  - Add visible panic overlay for mobile debugging (no console access on mobile browsers)
  - Make hidden textarea full-size with proper styling to ensure mobile browsers treat it as focusable

- [`0bece69`](https://github.com/omnidotdev/terminal/commit/0bece69c6c61958f1c03ad0015f2dc244dab8faf) Thanks [@coopbri](https://github.com/coopbri)! - fix(wasm): process exit UX and iOS Safari rendering

  - Show "[Process exited. Press Enter to restart.]" when shell exits instead of leaving a frozen terminal
  - Restart session on Enter after process exit (desktop keydown + mobile input)
  - Server sends `exited` WebSocket message when PTY reader detects shell exit (EIO/EOF)
  - Fix iOS Safari rendering by forcing WebGL backend (Safari's WebGPU has device-loss issues during glyph rendering)
  - Enable wgpu `webgl` feature for WebGL2 fallback support on WASM targets
  - Detect iOS/iPadOS via user agent and maxTouchPoints for backend selection
  - Fix FullRender cache path advancing by one cell width instead of full run width

## 0.2.2

### Patch Changes

- [`508fd31`](https://github.com/omnidotdev/terminal/commit/508fd319a5025519aaef2298fb347a0c0aa50447) Thanks [@coopbri](https://github.com/coopbri)! - Fix WASM frontend 404 on `omni-terminal serve` by building WASM artifacts in CI release workflow before compiling release binaries

## 0.2.1

### Patch Changes

- [`6a13bab`](https://github.com/omnidotdev/terminal/commit/6a13bab2c7ce5ef96e74e97dc01dd40e94cf95c1) Thanks [@coopbri](https://github.com/coopbri)! - Fix AUR PKGBUILD to build WASM frontend before main binary, resolving 404 on `omni-terminal serve`

## 0.2.0

### Minor Changes

- [`963a7a3`](https://github.com/omnidotdev/terminal/commit/963a7a36f39dbdf47b923debf82e65c00eaf6534) Thanks [@coopbri](https://github.com/coopbri)! - Add `omni-terminal serve` subcommand that starts a WebSocket PTY server with the WASM frontend embedded in the binary. Defaults to HTTPS with auto-generated self-signed certificate on 127.0.0.1:3000. Behind a default-on `serve` Cargo feature flag. Removes the standalone `web-server` crate.

## 0.1.3

### Patch Changes

- [`1b32bb7`](https://github.com/omnidotdev/terminal/commit/1b32bb7fe950d55727fb68372e1620c2f15d1605) Thanks [@coopbri](https://github.com/coopbri)! - Switch release profile from `panic = "abort"` to `panic = "unwind"`, fixing Ctrl+V segfault (stack smashing) on Wayland

## 0.1.2

### Patch Changes

- [`41221b7`](https://github.com/omnidotdev/terminal/commit/41221b7487a7e673c8a6016338410cbc9d7d509d) Thanks [@coopbri](https://github.com/coopbri)! - Replace smithay-clipboard with wl-paste/wl-copy subprocess calls, fixing Ctrl+V crash on Wayland caused by internal `.unwrap()` panics under `panic = "abort"`

## 0.1.1

### Patch Changes

- [`c7afbd4`](https://github.com/omnidotdev/terminal/commit/c7afbd4cb698dad8561f863b8eafbf0409badc93) Thanks [@coopbri](https://github.com/coopbri)! - - Fix native terminal 256-color support by preferring the `omni-terminal` terminfo (256 colors) over `xterm-omni-terminal` (8 colors)
  - Fix clipboard segfault on Wayland (copy/paste crashed the terminal) by disabling LTO which triggered undefined behavior in smithay-clipboard FFI

## 0.1.0

### Minor Changes

- [`a304ec1`](https://github.com/omnidotdev/terminal/commit/a304ec1d987b6748ae4c99dba8a6baac88dab7a1) Thanks [@coopbri](https://github.com/coopbri)! - Opening the aperture

  ### Multi-platform support

  - **Desktop** — native builds for macOS (universal binary), Linux (X11 and Wayland), and Windows (MSI installer)
  - **Web** — WebAssembly frontend with WebGPU rendering to HTML canvas, powered by an Axum-based WebSocket PTY server
  - **Android** — native app with Vulkan rendering, Arch Linux rootfs via proot with /sdcard binding, bundled busybox and terminfo bootstrap, foreground service for background persistence, and settings UI with theme selection and persistent preferences
  - **NPM** — distributed as `@omnidotdev/terminal` for embedding the web terminal

  ### Terminal features

  - Multi-session tab management with keyboard shortcuts (Ctrl+T / Ctrl+W) and mouse interaction
  - Text selection with copy-on-select (click-drag on web, long-press on Android)
  - Contextual Ctrl+C — copies selected text or sends SIGINT when nothing is selected
  - Scrollback buffer with touch-to-scroll and scroll position indicator (Android) and mouse wheel support (web/desktop)
  - Auto-scroll to bottom on user input
  - Bracketed paste, mouse reporting (SGR modes 1000/1002/1003/1006), and IME input support
  - Runtime opacity controls via keybindings
  - Nerd Font support with per-character font fallback
  - Dynamic background color updates via OSC 11
  - Dismissable config error banner instead of blocking error screen

  ### Network and security

  - Auto-generated self-signed TLS certificates for secure WebSocket connections
  - Per-session routing with UUID-based output forwarding
  - Session persistence across WebSocket reconnects with exponential backoff
  - All local IPs included in certificate SANs for flexible network access

  ### Build and packaging

  - Homebrew tap and AUR (binary and source) packaging
  - macOS universal DMG (x86_64 + aarch64 via lipo)
  - Linux tarball distribution
  - Optimized release profile — LTO, symbol stripping, panic abort, single codegen unit
