# Working on gpui-widgets

Read [docs/vision.md](docs/vision.md) for how the library works, and
[CONTEXT.md](CONTEXT.md) for the words we use. Use those words in code and
docs.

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

## Never the lowest common denominator

Every widget has one shared API, and each look may add **look options**
for what only its platform offers (see "Shared API and look options" in
`docs/vision.md`). When you design a widget, list what each platform can
do beyond the shared API and offer it as a look option, in the look's
public module (`gpui_widgets::<look>`), rather than leaving it out because
another platform lacks it. Other looks ignore a look option silently.
Record the platform's extras, and which became look options, in the
widget's design doc.
