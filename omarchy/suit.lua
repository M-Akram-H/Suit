-- Suit on Omarchy (written by suit-omarchy; remove with suit-omarchy remove).

-- A talk being presented full screen must not be locked away or blanked.
o.window("suit", { idle_inhibit = "fullscreen" })

-- The deck picker: SUPER + ALT + D.
o.bind("SUPER + ALT + D", "Suit decks", "omarchy-shell shell toggle suit.picker")
