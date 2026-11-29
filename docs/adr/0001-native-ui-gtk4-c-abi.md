# ADR 0001: GTK4 C ABI for the Linux desktop

- Status: **Accepted for P02 implementation; runtime qualification is still required**
- Decision date: 2026-11-29
- Baseline: upstream `main` source commit `e76d749be7ebcc0414e945a0cdfcb7ac0a314c76`; local decision branch starts at merge commit `28915583f6614a5991f09332d9c442d59ef53463`.
- Decision owner: repository maintainer.
- Scope: Linux desktop UI adapter only. This does not approve GTK use in the CLI, mail transport, authentication, crypto, or key storage.

## Decision and authorization

Use the system GTK4 **C ABI** from a small repository-authored C shim and a safe Rust wrapper. Do not add `gtk4` or other binding crates, generate bindings from third-party source, or copy GTK code into the repository. Keep the current CLI target free of GTK link dependencies; add a separate desktop target that links GTK only when that target is built.

The maintainer's message, “good to go,” arrived after P01's independent QA report recommended acceptance and after GTK4 C ABI was presented as the P02 platform choice. It is recorded as authorization to accept P01 and proceed with the documented GTK4 C ABI candidate through an in-repository shim. The P01 acceptance record is `evidence/P01-maintainer-acceptance.md`. This interpretation is limited to the P02 UI ABI; it does not approve any security facility in `docs/DEPENDENCIES.md`.

## Context and local inventory

P02 requires a native Linux UI with keyboard navigation and accessibility. The repository forbids a gtk-rs Cargo dependency and requires a narrow, reviewed OS interface boundary. The local host is Garuda Linux (`ID_LIKE=arch`), x86_64. The installed GTK4, GLib/GIO and AT-SPI development facilities are:

| Facility | Local version/package | License reported by package manager |
|---|---|---|
| GTK4 | `1:4.24.1-1` (`gtk4`); `pkg-config` version `4.24.1` | LGPL-2.1-or-later |
| GLib/GIO | `2.90.1-1` (`glib2`); `pkg-config` versions `2.90.1` | LGPL-2.1-or-later |
| AT-SPI | `2.62.1-1` (`at-spi2-core`); `pkg-config` version `2.62.1` | LGPL-2.1-or-later |
| GTK3 comparison | `1:3.24.52-2` (`gtk3`); `pkg-config` version `3.24.52` | LGPL-2.1-or-later |

Headers are installed at `/usr/include/gtk-4.0/gtk/gtk.h`; `cc` and `pkg-config` are installed. The GTK4 shared library is `/usr/lib/libgtk-4.so.1.2400.1`. The local GTK4 package reports an installed size of 54.04 MiB, and the library has 43 direct ELF `NEEDED` entries. `ldd /usr/lib/libgtk-4.so.1` reported 112 lines including the virtual DSO and transitive libraries; its dependency set includes GLib/GIO, Pango, Cairo, HarfBuzz, GdkPixbuf, GStreamer, graphics backends, font configuration, CUPS, Tinysparql, image codecs, X11 and Wayland components. This is a substantial native runtime footprint and must be measured in the desktop executable and package. These host versions are an inventory, not a support-lifetime guarantee; release qualification must record the distribution package versions and maintenance policy then in effect.

## Alternatives considered

- **GTK3 C ABI:** locally available and LGPL-2.1-or-later, with a similarly large package footprint. GTK4 is selected because it is the current GTK candidate already named by the UI specification and offers the target widget/accessibility stack without re-enabling gtk-rs. This ADR does not claim GTK3 is unsupported.
- **Direct X11/Wayland APIs:** would reduce toolkit surface but would leave OPEN Mail responsible for text widgets, layout, clipboard, input method and accessibility integration across display backends. That conflicts with the native-control and accessibility goals and would expand the in-house platform code substantially.
- **GTK Rust bindings:** rejected under the no external Cargo dependency rule.
- **A mandatory web UI:** rejected by the repository's `AGENTS.md` and the native desktop interaction requirements.

## ABI and ownership constraints

1. Keep `unsafe` FFI declarations in one Rust platform module. Prefer opaque handles and narrow `open_mail_*` C functions; do not expose GTK structs, macros, or `GObject` internals to Rust.
2. GTK objects and widget-tree operations are owned by the GTK main thread. The wrapper must not make GTK pointers `Send` or `Sync`, call GTK from worker threads, or retain borrowed pointers past their GTK-owned lifetime.
3. The shim owns callback bridging, signal disconnection and GTK-specific reference management where needed. Document each returned handle's ownership, who frees it, callback lifetime, and whether text is borrowed or copied. Prefer copied UTF-8 buffers with explicit lengths for data crossing into Rust.
4. No mail parsing, persistence, network access, secrets or account logic belongs in the shim. UI input is untrusted. Text rendered from messages must remain inert, and unsupported controls must be absent or disabled.
5. Link dynamically to the installed system GTK4. Do not statically bundle GTK or copy its implementation. Preserve the CLI target's existing no-GTK link set.

## Build integration and verification

Build a repository-owned C shim with the preinstalled system compiler and flags from `pkg-config gtk4`. A repository-local `build.rs` may invoke only those local tools, must fail closed when headers or ABI are missing, and must never fetch source or packages. Do not add the `cc` crate or any other Cargo dependency. Emit explicit Cargo native link directives for the desktop target and record the resulting executable's `ldd`/ELF dependency inventory.

Before linking, check C headers against the installed pkg-config version. During implementation, compile with warnings enabled; isolate GTK callbacks and handles; run offline locked Cargo checks/builds; inspect both CLI and desktop link sets. Runtime acceptance remains P02's separate Linux launch, keyboard, resize, preview-pane and accessibility checks in `docs/PHASE_GATES.md` and `docs/UI_OUTLOOK2000.md`. No runtime check was performed by this decision record.

## Reversibility and risks

The adapter is isolated behind the repository-owned C ABI and an independent desktop target. If GTK4 cannot satisfy accessibility/runtime acceptance or its native footprint is unacceptable, disable the desktop target and replace the shim behind the same UI model; do not silently switch system toolkits. No persisted mail format depends on GTK. The main unresolved risks are the broad transitive runtime dependency tree, packaging requirements across distributions, display-session variance, and accessibility behavior that has not yet been exercised.

## Evidence commands and results

Commands run on the decision host:

- `cat /etc/os-release` — Garuda Linux, Arch-derived rolling release, x86_64.
- `pkg-config --modversion gtk4 glib-2.0 gio-2.0 atspi-2` — `4.24.1`, `2.90.1`, `2.90.1`, `2.62.1`.
- `pkg-config --cflags gtk4` — exited 0; returned installed GTK4/GLib/Pango/Cairo/Graphene headers and include paths.
- `pkg-config --libs gtk4` — exited 0; returned `gtk-4`, Pango, HarfBuzz, GdkPixbuf, Cairo, Graphene, GIO/GObject/GLib and Vulkan link flags.
- `pacman -Qi gtk4 glib2 at-spi2-core` — exited 0; package versions and LGPL-2.1-or-later licenses as listed above.
- `pacman -Qo /usr/lib/libgtk-4.so.1 /usr/include/gtk-4.0/gtk/gtk.h /usr/lib/libatspi.so` — exited 0; files owned by `gtk4` and `at-spi2-core` packages.
- `pkg-config --modversion gtk+-3.0` and `pacman -Qi gtk3` — exited 0; GTK3 comparison version/license as listed above.
- `readelf -d /usr/lib/libgtk-4.so.1 | rg '\(NEEDED\)' | wc -l` — `43` direct dependencies.
- `ldd /usr/lib/libgtk-4.so.1 | wc -l` — `112` lines including transitive libraries.
- `cc --version` — compiler present; full version is to be recorded with the P02 build evidence.

The first attempted Debian package query (`dpkg-query`) was unavailable because the host is Arch-derived; package ownership and license evidence were obtained with `pacman`. No packages were installed. No GTK program was built or launched in this ADR task.

## Next owner

Desktop implementer: add the isolated GTK4 C shim and safe Rust adapter, then build the native shell with synthetic data. QA/UX independently performs actual Linux interaction and accessibility checks. Integrator records the CLI and desktop link inventories. The maintainer retains release authority.
