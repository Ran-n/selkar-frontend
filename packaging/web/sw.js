/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:33:57.701608
+ Revised: 	2026/12/24 17:23:40.467868
*/

// The web release's service worker: it keeps this build's files and serves them from there, so the app opens without a
// connection and says so itself.
//
// build.py writes BUILD above this: the build's id (a digest of its files) and the files to keep. Everything the page
// asks for comes from this build's cache, the page too, so one visit never mixes two builds. A new build's worker fills
// its own cache, then waits; the next visit has it take over and reloads once (register.js). The server's
// answers, under /api, are never kept here.
"use strict";

const SITE = "selkar-site-";
const CACHE = `${SITE}${BUILD.id}`;
const INDEX = new URL("./", self.location).href;

self.addEventListener("install", (event) => {
  // no-cache: the browser may still hold the previous build's files; an unchanged one costs a 304, not a download
  event.waitUntil(
    caches.open(CACHE).then((cache) => cache.addAll(BUILD.files.map((f) => new Request(f, { cache: "no-cache" }))))
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys()) {
        if (key.startsWith(SITE) && key !== CACHE) await caches.delete(key);
      }
      await self.clients.claim();
    })()
  );
});

self.addEventListener("message", (event) => {
  if (event.data === "activate") self.skipWaiting();
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  const isAsset = request.url.startsWith(INDEX) && !request.url.startsWith(`${INDEX}api/`);
  if (request.method === "GET" && isAsset) event.respondWith(respond(request));
});

async function respond(request) {
  const cache = await caches.open(CACHE);
  return (await cache.match(request.mode === "navigate" ? INDEX : request)) ?? fetch(request);
}
