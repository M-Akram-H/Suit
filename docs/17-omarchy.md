# Suit on Omarchy

With Suit [installed](02-installing.md), run this as yourself, from the source folder
(where [the Arch package](02-installing.md#with-a-package-on-arch-and-omarchy) installed Suit, the command is `suit-omarchy`):

```bash
omarchy/suit-omarchy
```

The bar widget and the deck picker start Suit as `suit`, so it has to be on your `PATH`.

That sets up:

- **A widget on the bar** (`suit.decks`): the decks you opened lately, each to be opened or
  presented; a right click starts a new one.
- **A deck picker** (`suit.picker`), on **Super+Alt+D**: type to find a deck, **Enter**
  opens it, **Shift+Enter** presents it.
- **A window rule**, so that the screensaver and the lock stay away while you present.

`suit-omarchy remove` (or `omarchy/suit-omarchy remove`) takes all of it away. The rule and the key are in
`~/.config/hypr/suit.lua`, which `hyprland.lua` is made to load; the plugins are in
`~/.config/omarchy/plugins/`.

**The theme needs nothing set up.** With Suit's look on **System**, as it is at first, the
window takes the colours of your Omarchy theme, and changes with it while it is open. The
**Light** and **Dark** looks are Suit's own, as everywhere. What is on a slide keeps the
deck's colours.
