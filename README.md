# portfolio.bosatek.com

A scroll-driven tour of a 3D house where every room is a project, with my snowboard collecting a sticker at each stop. At the end you can ride it down a mountain.

No build step, no libraries, no trackers. Open `index.html` through any web server and it runs.

- `index.html`, `style.css`, `app.js`: the site and the ride through the house.
- `snowboarding/`: the game. `mountain.js` is the terrain, jumps, rails, physics and scoring, `chase.js` is the camera, `game.js` draws it all and reads the controls. Nothing in here downloads until someone opens it.
- `gl.js`: the small 3D core both of them share.
- `house/`: the house, its room textures, the trees and the mountains. Rooms ending in `-1` are for phones, `-2` are the sharp ones for big screens.
- `still/`: photos of each stop, shown until the 3D is ready and on devices that can't run it.
- `live/`: pictures for the gallery. `more/`: the pictures and videos in each project's popup, taken from that project's own repo.
- `board.mesh`, `board.webp`: the snowboard, bindings and stickers.
- The security policy is in the first lines of each `index.html`. It only allows files from this site, so anything new has to be hosted here.
