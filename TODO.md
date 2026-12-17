- Read about the best way to model our overall game state
  - Gamestate concepts:
    - https://github.com/bevyengine/bevy/blob/latest/examples/state/
    - https://github.com/bevyengine/bevy/blob/latest/examples/showcase/game_menu.rs
    - We have basic gamestate now but `bevy_gearbox` (see below) may be a better overall solution

- Think about rewriting some of our setup as scenes using BSN. Even if we leave the existing stuff alone, the menu almost certainly should be in that

- Get the performance / fps / frametiming / etc stuff set up, because I need to see how many cheeses I can render
  - https://bevy-cheatbook.github.io/cookbook/print-framerate.html this is outdated (bevy 0.13)
  - [bevy_perf_hud](https://github.com/ZoOLForge/bevy_perf_hud) is outdated too, but maybe I can update it myself or use it for reference

- Have the splash screen pre-load assets and `click to continue` instead of the timer
  - https://crates.io/crates/bevy_asset_loader

- https://github.com/TheBevyFlock/bevy_cli?tab=readme-ov-file See if this is any use, it claims to have some tooling to make building WASM easier
  - https://thebevyflock.github.io/bevy_cli/intro.html
- [`bevy_rand`](https://github.com/Bluefinger/bevy_rand) could be used to set up specific RNG streams with reusable seeds etc

- Build as WASM and deploy to 25centsapound, or maybe sophie.fail
- Make it a discord activity
  - https://docs.discord.com/developers/platform/activities
- Rich presence?
  - https://docs.discord.com/developers/platform/rich-presence

- Attribution/Credits
  - SpriteSheet: in credits.txt
  - Cheese: https://pixerelia.itch.io/vf-cheesery
  - Audio:
    - Dark Fantasy Studio see [license](file://lilnasx.local/Public/UE/Sounds/Dark%20Fantasy%20Studio-%20PIXEL%20Faster%20stronger%20harder/Premium%20license/PREMIUM%20LICENCE%20LASER%20GUN.pdf) for details on how to attribute
    - soundsbits need to check on exactly how to attribute \\lilnasx.local\Public\UE\Sounds\A Sound Effect SFX sampler 2016\SoundBits_Screams & Shouts_1_and_2

- We're pulling in an LDTK map with bevy_ecs_ldtk
  - Need to lean into this more for some cleanup - use the entities in the maps to determine where to spawn the player etc

- bevy_pixmap doesn't seem to work real well, there's issues with resizing windows unless we're set to specific sizes (ratio?) and just using the default 2d orthographic projection from the LDTK examples works fine. Take it out unless I find something that makes it look better.

- Doing movement by adding linear velocity and default friciton ect, this makes movement extremely floaty and crappy
  - Movement is still floaty and crappy, but we have wall collision.
  - Problems:
    - Movement is still floaty (little less so with the tuning)
    - I believe what we want is the MoveAndSlide stuff in Avian, which will let us decide which collisions we want Avian to handle and which ones we should ignore.
- Need to figure out how to filter CollidingEntities (or do cheese collision differently) because right now it despawns walls as you hit them

- Cheese collides with walls, and can spawn in places where it can't reach. Either need to only have it collide with Sophie (Avian has a version of collision channels), or implement pathfinding of some kind (harder)

- Player z-index is jank. Spawn location of the map bundle is also jank. Need to use the ldtk integration to spawn the player using the entity config in the map (player spawn location) which should solve both of these

- More sophisticated follow camera - instead of syncing directly to the player, player should move freely within approx 1/2 of the screen area, with that viewport moving as the player moves away from the screen center. Haven't thought out exactly how this would work.

- Gotta build our own maps:
  - https://kenney.nl/assets/category:2D

# Things that are overkill for current scope, but should be looked into anyway, both because they might be simpler even if they're overpowered, and because they might be enable future funtionality

- https://github.com/DEMIURGE-studio/bevy_gearbox

- https://crates.io/crates/bevy_gauge
  - Can use it for things like the health / damage mechanics immediately, almost certainly what we want for full survivor-style gameplay
- Look at https://github.com/idanarye/bevy-tnua
  - tnua is very much overkill and is mostly about real 3d simulated movement. It's probably not useful even for our full gameplay scope

- Gameplay:
  - Cheese will spawn in. It will spawn in with X health, which will drain over time. When health hits 0, the cheese despawns
  - Cheese will move in a chaotic pattern but generally toward Sophie
  - If it hits Sophie:
    - Do damage equal to the cheeses remaining health
    - Play the "emote" animation from the spitesheet
    - Hitstun (inputs blocked), knockback (along the impact vector and proportional to the damage done), hit immunity
    - When health is 0 you die
  - Potential future gameplay stuff:
    - Health pickups (hot water bottle)
    - Maybe other kinds of powerup
      - spice bags?
    - Full survivor-style gameplay that lets you fight back against the cheese, add more enemies etc
    - Is it true that nobody has made Tummyache Survivors yet?
