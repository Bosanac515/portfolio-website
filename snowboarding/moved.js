// The game lives at ride.bosatek.com now. Links to one particular mountain still work, and stars and best scores come along
(() => {
  let hash = /^#mountain=[0-9a-z]{1,7}$/.test(location.hash) ? location.hash : '';
  if (!hash) try {
    const best = {}; let stars = JSON.parse(localStorage.getItem('ride-stars') || 'null');
    for (let i = 0; i < localStorage.length; i++) { const k = localStorage.key(i), v = +localStorage.getItem(k); if (k.startsWith('ride-best-') && v > 0) best[k.slice(10)] = v; }
    if (!Array.isArray(stars) || !stars.some(Boolean)) stars = null;
    if (stars || Object.keys(best).length) hash = '#from=' + encodeURIComponent(JSON.stringify({ stars, best }));
  } catch { }
  location.replace('https://ride.bosatek.com/' + hash);
})();
