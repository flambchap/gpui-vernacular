# Working on gpui-vernacular

**Goal:** write your desktop UI once, in Rust, and have it look and behave
natively on macOS, Windows and each major Linux desktop. Then go further on
any platform you care about, without leaving the library.

Read [docs/vision.md](docs/vision.md) for why the library exists and how it
works, and [CONTEXT.md](CONTEXT.md) for the words we use. Use those words in
code and docs. Make every decision in the light of the goal and the rules
below; when they conflict with a request, say so.

## Native beats looking the same everywhere

Copy each platform's own conventions, even when that makes the looks differ
from each other. Never make one look resemble another for consistency.

## The shared API always works

Everything in a widget's shared API must draw in every look. When a
platform has no such widget, draw its closest native equivalent. Never make
the shared API fail to compile, panic or refuse to draw in some look.

## Never the lowest common denominator

Every widget has one shared API, and each look may add **look options**
for what only its platform offers (see "Shared API and look options" in
`docs/vision.md`). When you design a widget, list what each platform can
do beyond the shared API and offer it as a look option, in the look's
public module (`gpui_vernacular::<look>`), rather than leaving it out because
another platform lacks it. Other looks ignore a look option silently.
Record the platform's extras, and which became look options, in the
widget's design doc.

Look options exist in every build, so apps use them without `cfg`.
Controls that exist on only one platform become **look widgets** in the
same module, compiled only with that look.

## Any look previews exactly on any machine

In a debug build, `GPUI_VERNACULAR_LOOK=<look>` must draw an app exactly as
on that platform, on any machine: the same sizes, colors, fonts, behavior
and look options, with the platform's default settings rather than the
host's. Previews are how we debug looks, so a difference is a bug. When you
add anything a look reads from its platform (a setting, a font, a system
color), make the preview fall back to the platform's default, and bundle
what the host may lack when its license allows. See "Previews" in
[docs/design/looks.md](docs/design/looks.md).

## Each platform gets its own look

macOS always draws `MacOs` and Windows always `Windows11`; no other look
stands in for them. Only Linux has a fallback: when the desktop is unknown
or its look isn't built yet, it gets `Adwaita`.

## Fast and light

Apps built with the library should be much faster and lighter than
WebView-based apps (Electron, Tauri, Dioxus) and JVM toolkits like SWT. Don't
chase every CPU cycle, but:

- never do blocking work or system calls while rendering;
- never cause a redraw without a reason.

## Draw, don't wrap

Every control is drawn with GPUI. Never embed or wrap real native controls
(see [ADR 0001](docs/adr/0001-draw-instead-of-wrapping-native-controls.md)).

## Every new feature gets two docs

When you add a widget or another piece of public functionality, write both
in the same change:

1. **A user guide**, `docs/guide/<feature>.md`, for developers using the
   library: how to use it, with examples, and what isn't available yet.
   Add short rustdoc on every public type and method too, pointing to the
   guide.
2. **A design doc**, `docs/design/<feature>.md`, for us, the library's
   developers: what each platform does, the decisions we took and why, what
   is out of scope, and each look's measured values with their source.

Then add the feature to the table in `docs/vision.md` under "Widgets".
When a feature changes, update both docs in the same change.
