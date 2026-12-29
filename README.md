# portfolio.bosatek.com

A scroll-driven tour of a 3D house where every room is a project, with my snowboard collecting a sticker at each stop. At the end you can ride it down a mountain.

No libraries, no trackers. Open `index.html` through any web server and it runs. The only thing that needs building is the game's engine, and only if you change it: `snowboarding/engine/build.sh` (needs Rust). `cargo test --release` in that folder rides every mode with bots.

- `index.html`, `style.css`, `app.js`: the site and the ride through the house.
- `snowboarding/`: the game. Nothing in here downloads until someone opens it.
  - The modes: a campaign of fifteen missions, The Run, Heli Drop, Big Air, Endless, Trick Jam and Free Ride. Missions give stars, and stars unlock gear.
  - `engine/`: the mountain, physics, tricks, scoring and camera, written in Rust. It is built to `ride.wasm`, which is what the browser runs. `peak.rs` makes the open mountain for Heli Drop from a number, `tiles.rs` decides how much detail each piece of it needs, `drift.rs` is the soft snow and the tracks in it, and `horizon.rs` works out what a ridge is hiding so it can be skipped.
  - `engine.js` loads it, `draw.js` draws what it says, `land.js` draws the open mountain, `sound.js` makes the sounds, `game.js` does the menus and controls.
  - `campaign.js`: the missions and their goals. `gear.js`: everything the rider can wear and how many stars it takes. Both are plain lists, so adding to them is a one-line change. `ghost.js`: your best run, replayed beside you.
  - `props.mesh`: trees, rocks, cabins, the chairlift, the helicopter and the rest. `gear.mesh`: hats, the backpack and its airbag; it only downloads when somebody wears one. `range.webp`: the far mountains, stored as directions so they can be lit at any time of day. `rider.mesh`: the snowboarder.
  - Scores, stars, gear and ghosts stay in the visitor's own browser. `/snowboarding/#mountain=` and a code opens one particular mountain.
- `gl.js`: the small 3D core both of them share.
- `house/`: the house, its room textures, the trees and the mountains. Rooms ending in `-1` are for phones, `-2` are the sharp ones for big screens.
- `still/`: photos of each stop, shown until the 3D is ready and on devices that can't run it.
- `live/`: pictures for the gallery. `more/`: the pictures and videos in each project's popup, taken from that project's own repo.
- `board.mesh`, `board.webp`: the snowboard, bindings and stickers. The picture holds the deck on the left, the base in the middle and the stickers on the right.
- The security policy is in the first lines of each `index.html`. It only allows files from this site, so anything new has to be hosted here. The game's page also allows WebAssembly, for the engine.
