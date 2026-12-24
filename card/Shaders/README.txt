# Shaders

slot can draw games with shaders made for RetroArch. They have to be the GLSL
kind, whose presets end in .glslp. The newer kind, .slangp, can't be used.
Most shaders come in both. The GLSL ones are here:

  https://github.com/libretro/glsl-shaders

or in RetroArch's own shaders/shaders_glsl folder.

Copy a preset here together with the folders it uses, which are usually
called "shaders" and "resources" and sit beside it:

  Shaders/gameboy.glslp
  Shaders/shaders/gameboy/...

A preset in this folder can be picked for every system. One in a folder named
after a system is offered for that system only: GBA, GB, GBC, WS, PokeMini
or Lynx. The folders it uses go in there with it.

Then pick it in Settings, Screen, or in a game under Settings. It comes after
slot's own shaders.

If it says "can't run here", the handheld can't draw that one, and the game
shows without a shader. Big shaders can slow a game down. If one does, pick
another.
