# portfolio.bosatek.com

A scroll-driven tour of a 3D house where every room is a project, with my snowboard collecting a sticker at each stop. At the end a link takes you to the game where you ride it down a mountain: [ride.bosatek.com](https://ride.bosatek.com), which has [its own repo](https://github.com/Bosanac515/Ride).

No libraries, no trackers. Open `index.html` through any web server and it runs.

- `index.html`, `style.css`, `app.js`: the site and the ride through the house.
- `snowboarding/`: sends old links to the game's own site, and takes stars and best scores along.
- `gl.js`: the small 3D core the ride is drawn with.
- `house/`: the house, its room textures, the trees and the mountains. Rooms ending in `-1` are for phones, `-2` are the sharp ones for big screens.
- `still/`: photos of each stop, shown until the 3D is ready and on devices that can't run it.
- `live/`: pictures for "Live right now", 760 by 524 (960 by 576 for the wide ones). After replacing one, raise the `?v=` number on its line in `index.html`. `more/`: the pictures and videos in each project's popup, taken from that project's own repo.
- `board.mesh`, `board.webp`: the snowboard, bindings and stickers. The picture holds the deck on the left, the base in the middle and the stickers on the right.
- The security policy is in the first lines of `index.html`. It only allows files from this site, so anything new has to be hosted here.
