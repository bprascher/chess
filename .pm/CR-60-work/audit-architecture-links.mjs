#!/usr/bin/env node
// Audit local Markdown references to the live architecture description and log.
// Uses Marked from the locally installed Mermaid CLI dependency tree.
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const root = process.cwd();
const markedRoot = process.env.MARKED_SEARCH_PATH ??
  '/opt/homebrew/Cellar/mermaid-cli/12.2.0/libexec/lib/node_modules/@mermaid-js/mermaid-cli';
const require = createRequire(import.meta.url);
const markedUrl = pathToFileURL(require.resolve('marked', { paths: [markedRoot] })).href;
const marked = await import(markedUrl);
const targetPaths = ['docs/architecture.md', 'docs/architecture-changelog.md'];
const targets = new Set(targetPaths.map((name) => path.resolve(root, name)));
const markdownFiles = [];

function walk(directory) {
  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    if (['.git', 'node_modules', 'target', '.beads'].includes(entry.name)) continue;
    const fullPath = path.join(directory, entry.name);
    if (entry.isDirectory()) walk(fullPath);
    else if (entry.isFile() && entry.name.toLowerCase().endsWith('.md')) markdownFiles.push(fullPath);
  }
}

walk(root);

const anchors = new Map();
for (const file of targets) {
  const source = fs.readFileSync(file, 'utf8');
  const ids = new Set();
  const slugger = new marked.Slugger();
  marked.walkTokens(marked.lexer(source), (token) => {
    if (token.type === 'heading') ids.add(slugger.slug(token.text));
  });
  for (const match of source.matchAll(/\bid\s*=\s*["']([^"']+)["']|<a\s+name\s*=\s*["']([^"']+)["']/gi)) {
    ids.add(match[1] || match[2]);
  }
  anchors.set(file, ids);
}

let checked = 0;
const failures = [];
for (const sourceFile of markdownFiles) {
  const tokens = marked.lexer(fs.readFileSync(sourceFile, 'utf8'));
  marked.walkTokens(tokens, (token) => {
    if (!['link', 'image'].includes(token.type)) return;
    const href = token.href || '';
    if (!href || /^(?:[a-z][a-z0-9+.-]*:|\/\/)/i.test(href)) return;

    let decoded;
    try { decoded = decodeURIComponent(href); } catch { decoded = href; }
    const hashAt = decoded.indexOf('#');
    const fragment = hashAt >= 0 ? decoded.slice(hashAt + 1) : '';
    const relativePath = hashAt >= 0 ? decoded.slice(0, hashAt) : decoded;
    const target = relativePath
      ? path.resolve(path.dirname(sourceFile), relativePath)
      : sourceFile;
    if (!targets.has(target)) return;

    checked++;
    if (!fs.existsSync(target)) {
      failures.push(`${path.relative(root, sourceFile)} -> ${href}: missing file`);
      return;
    }
    if (!fragment || /^L\d+(?:-L\d+)?$/i.test(fragment)) return;
    if (target.toLowerCase().endsWith('.md') && !anchors.get(target)?.has(fragment)) {
      failures.push(`${path.relative(root, sourceFile)} -> ${href}: missing heading anchor`);
    }
  });
}

console.log(`Scanned ${markdownFiles.length} Markdown files; checked ${checked} inbound local references to ${targetPaths.join(' and ')}; ${failures.length} unresolved targets.`);
for (const failure of failures) console.error(failure);
process.exitCode = failures.length ? 1 : 0;
