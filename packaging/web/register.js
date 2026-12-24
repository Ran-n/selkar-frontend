/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:33:58.080823
+ Revised: 	2026/12/24 17:23:40.371354
*/

// Puts the service worker (sw.js) in place; build.py adds this to index.html.
//
// Registered once the app has drawn its first screen: on a first visit the page is still fetching the same files. A
// worker already waiting (a new build) takes over as the page opens, which then reloads once from the new build. Every
// other open tab reloads with it: the new worker drops the old build's files, which those tabs still read.
(() => {
  "use strict";
  if (!("serviceWorker" in navigator)) return;
  const sw = navigator.serviceWorker;

  // a page no worker served (a first visit) has nothing old to lose when one takes over
  if (sw.controller) sw.addEventListener("controllerchange", () => location.reload(), { once: true });

  sw.getRegistration().then((registration) => {
    if (registration?.waiting && sw.controller) registration.waiting.postMessage("activate");
  });

  const register = () => sw.register("sw.js").catch((error) => console.warn("Selkar won't open offline:", error));
  const main = document.getElementById("main");
  if (main.childElementCount > 0) return register();
  const drawn = new MutationObserver(() => {
    if (main.childElementCount === 0) return;
    drawn.disconnect();
    register();
  });
  drawn.observe(main, { childList: true });
})();
