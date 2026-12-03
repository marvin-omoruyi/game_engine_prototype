# How to fly with `bevy_feathers`

You can't fly without feathers, so let's learn how to fly today!

The core idea we need to understand how we can use feathers is that feathers, at the end of the day, is simply an implementation of `bevy_ui_widgets`. It's effectively someone's opinion on how UI (for the future Bevy editor) should look and behave. If you have used `bevy_ui_widgets` before, this should feel especially familiar by the end of this overview. Because feathers is an implementation of `bevy_ui_widgets`, the scenes that the crate features can be directly referenced and used, with minimal hassle. If this doesn't make sense then soz my bad but you will see what I mean as we continue.

## Controls

Controls are presets for all of the interactable widgets. Things like buttons, textboxes, checkboxes, anything that can be directly manipulated or activated lives here. For me, I like to import all of them into the file using `*`, because doing them one by one is a p.i.t.a unless you're only using like 2 of them.

Let's start with a button
