# How to fly with `bevy_feathers`

You can't fly without feathers, so let's learn how to fly today!

The core idea we need to understand how we can use feathers is that feathers, at the end of the day, is simply an implementation of `bevy_ui_widgets`. It's effectively someone's opinion on how UI (for the future Bevy editor) should look and behave. If you have used `bevy_ui_widgets` before, this should feel especially familiar by the end of this overview. Because feathers is an implementation of `bevy_ui_widgets`, the scenes that the crate features can be directly referenced and used, with minimal hassle. If this doesn't make sense then soz my bad but you will see what I mean as we continue.

## IMPORTANT

This is for v0.20 of Bevy. Versions before or after may not work the same as what I am about to cover. You should have basic knowledge on how to use the Bevy engine, and probably a little bit of experience either with CSS or `bevy_ui_widgets`, but you do not need to be even close to an expert!

To make sure this works properly, you must make sure all of this is complete;

- Add bevy_feathers as a feature of Bevy (`cargo add bevy --features bevy_feathers`)
- Import `bevy::feathers::dark_theme::create_dark_theme` (we are going to use the dark theme, since as of v0.20 that's the only one)
- Import `bevy::feathers::theme::{ThemeBackgroundColor, UiTheme}`
- Insert resource `UiTheme(create_dark_theme())` into the App (`App::new().insert_resource(UiTheme(create_dark_theme()))`), along with anything else your app will use

## The basics

Firstly, we will make a frame. It's not necessary, but it is idiomatic and gives our GUI widgets a place to live. This frame will be what we use to insert and organise the widgets we will be using. I am using a really simple prefab I just made, just so we can make frames easily, without writing this boilerplate every time. If you put this in its own file, make sure it is made a module, and that `frame()` is public, otherwise the method will be inaccessible outside of the sister modules it is defined with.

```
use bevy::{
    feathers::{theme::ThemeBackgroundColor, tokens},
    prelude::*,
};

// implementing a basic frame. We use the Node component, and then the 'ThemeBackgroundColor' and input the window
// background colour, so that if the theme changes, the background colour will change automatically without us needing
// to change it ourselves. Very cool!
pub fn frame() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::FlexStart,
            justify_content: JustifyContent::FlexStart,
            display: Display::Flex
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
    }
}
```

This creates a frame, in which we can insert widgets

## Controls

**!! required modules:**
`use bevy::feathers::{display::caption, controls::*}`

Controls are presets for all of the interactable widgets. Things like buttons, textboxes, checkboxes, anything that can be directly manipulated or activated lives here. For me, I like to import all of the controls into the file using `use bevy::feathers::controls::*`, because doing them one by one is a p.i.t.a unless you're only using like 2 of them. Make sure you have enabled the bevy_feathers feature and imported the respective, otherwise this (obviously) won't work.

Let's start with a button.

To make a button scene, we can use the bsn! macro, along with the control we would like to use. I will use FeathersButton, since it is the simplest one.

```
fn button() -> impl Scene {
    bsn! {
        @FeathersButton
        Children [ @caption("Button") ]
    }
}
```

`@FeathersButton` is just referencing a scene that is already defined for us, describing how a button should look.
`Children [ @caption("Button") ]` is just adding a feathers styled caption to our button.

If we make a system containing `commands.spawn_scene(button())` and assign said system to the `Startup` schedule, it should look like a basic styled button!

See, easy peasy!

These instructions apply for most controls, at least of the ones I've used. Each control has different uses, of course, so check the documentation on crates.io to see what widget you should use for a certain job. Feathers is quite a dense widget library now, so you should be able to find widget for basically any tool you are trying to make.
