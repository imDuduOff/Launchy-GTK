import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const pages = ["index.html", "gamecheck.html", "downloads.html", "docs.html"];

test("all local HTML references exist", () => {
  for (const page of pages) {
    const pagePath = resolve(root, page);
    const html = readFileSync(pagePath, "utf8");
    for (const match of html.matchAll(/(?:src|href)="([^"]+)"/g)) {
      const reference = match[1];
      if (reference.startsWith("#") || /^[a-z][a-z0-9+.-]*:/i.test(reference)) continue;
      const target = resolve(dirname(pagePath), reference.split("#")[0]);
      assert.ok(existsSync(target), `${page} references missing ${reference}`);
    }
  }
});

test("the site does not load remote assets", () => {
  for (const page of pages) {
    const html = readFileSync(resolve(root, page), "utf8");
    assert.doesNotMatch(html, /<(?:script|img|link)\b[^>]*(?:src|href)="https?:/i);
  }
  const css = readFileSync(resolve(root, "assets/css/base.css"), "utf8");
  assert.doesNotMatch(css, /url\(\s*["']?https?:/i);
});

test("every page loads the local module entrypoint", () => {
  for (const page of pages) {
    const html = readFileSync(resolve(root, page), "utf8");
    assert.match(html, /<script type="module" src="assets\/js\/core\/main\.js"><\/script>/);
    assert.match(html, /prefers-reduced-motion|data-reveal/);
  }
});

test("the website contains no empty directories", () => {
  const visit = (directory) => {
    const entries = readdirSync(directory);
    assert.ok(entries.length > 0, `empty directory: ${directory}`);
    for (const entry of entries) {
      const path = resolve(directory, entry);
      if (statSync(path).isDirectory()) visit(path);
    }
  };
  visit(root);
});
