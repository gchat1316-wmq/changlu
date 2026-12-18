/**
 * [INPUT]: 官网模板、平台配置、静态资源和 Three.js 页尾粒子字。
 * [OUTPUT]: 生成 dist、资源版本与 JSON-LD 的 CSP 哈希。
 * [POS]: 官网构建入口。下载区与 Agent 清单共用发布数据。
 * [PROTOCOL]: Update this header on change, then check AGENTS.md
 */

import { createHash } from "node:crypto";
import {
	cp,
	mkdir,
	readdir,
	readFile,
	rm,
	stat,
	writeFile,
} from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const root = fileURLToPath(new URL("../", import.meta.url));
const config = JSON.parse(await readFile(`${root}site.config.json`, "utf8"));
if (!/^[a-f\d]{8}(-[a-f\d]{4}){3}-[a-f\d]{12}$/i.test(config.umamiWebsiteId)) {
	throw new Error(
		"A registered Umami website ID is required to build production.",
	);
}
const releaseBase = "https://github.com/joeseesun/capwise/releases";
const platformInfo = {
	"windows-x64": [
		"windows",
		"Windows",
		"x64 · 安装程序",
		"Capwise-Windows-x64-Setup.exe",
	],
	"mac-arm": ["apple", "macOS", "Apple Silicon · 13.3+", "Capwise.dmg"],
	"linux-x64": [
		"linux",
		"Linux",
		"x64 · Debian / Ubuntu",
		"Capwise-linux-x86_64.deb",
	],
	"mac-intel": ["apple", "macOS", "Intel", "Capwise-macOS-Intel.dmg"],
};
const links = Object.entries(platformInfo).map(
	([key, [icon, label, arch, asset]]) => {
		const stable = key === "mac-arm";
		const tag = stable ? "latest" : config.previewDownloads[key];
		if (!stable && !/^v\d+\.\d+\.\d+-platform-preview\.\d+$/.test(tag))
			throw new Error(`Invalid release for ${key}`);
		const note = stable ? "正式版" : `预览版 · ${tag.split("-")[0]}`;
		const url = `${releaseBase}/${stable ? "latest/download" : `download/${tag}`}/${asset}`;
		const release = `${releaseBase}/${stable ? "latest" : `tag/${tag}`}`;
		const format = asset.slice(asset.lastIndexOf("."));
		return { key, icon, label, arch, format, note, url, release };
	},
);
const downloads = links
	.map(
		({ key, icon, label, arch, format, note, url, release }) =>
			`<li id="${key}"><svg class="platform" aria-hidden="true"><use href="#i-${icon}"></use></svg>
	<div><strong>${label}</strong><p>${arch}</p></div><a class="release" href="${release}">${note} ↗</a>
	<a class="button" href="${url}" aria-label="下载 ${label} ${arch} ${note} ${format}" data-umami-event="download-${key}">下载 ${format}</a></li>`,
	)
	.join("");
const sourceHtml = await readFile(`${root}index.html`, "utf8");
const scene = await build({
	entryPoints: [`${root}letters.js`],
	bundle: true,
	minify: true,
	format: "esm",
	target: "es2020",
	write: false,
	banner: {
		js: `/*! ${await readFile(`${root}node_modules/three/LICENSE`, "utf8")} */`,
	},
});
const bundle = scene.outputFiles[0].contents;
const assetHash = createHash("sha256")
	.update(sourceHtml)
	.update(downloads)
	.update(bundle)
	.update(JSON.stringify(config));
for (const path of (
	await readdir(`${root}public`, { recursive: true })
).sort()) {
	const absolute = `${root}public/${path}`;
	if (!(await stat(absolute)).isFile()) continue;
	assetHash.update(path).update(await readFile(absolute));
}
const version = assetHash.digest("hex").slice(0, 12);
await rm(`${root}dist`, { recursive: true, force: true });
await mkdir(`${root}dist`, { recursive: true });
await cp(`${root}public`, `${root}dist`, { recursive: true });
await writeFile(`${root}dist/letters.js`, bundle);
const html = sourceHtml
	.replaceAll("__UMAMI_ID__", config.umamiWebsiteId)
	.replaceAll("__ASSET_VERSION__", version)
	.replace("__PLATFORM_DOWNLOADS__", downloads)
	.replace(
		'"__DOWNLOAD_URLS__"',
		JSON.stringify(links.map((link) => link.url)),
	);
const jsonld = html.match(
	/<script type="application\/ld\+json">([\s\S]*?)<\/script>/,
)?.[1];
if (!jsonld) throw new Error("Product structured data is missing.");
JSON.parse(jsonld);
const hash = createHash("sha256").update(jsonld).digest("base64");
const headers = (await readFile(`${root}public/_headers`, "utf8")).replaceAll(
	"__JSONLD_HASH__",
	hash,
);
const worker = (await readFile(`${root}public/sw.js`, "utf8")).replaceAll(
	"__ASSET_VERSION__",
	version,
);
await writeFile(`${root}dist/index.html`, html);
await writeFile(`${root}dist/_headers`, headers);
await writeFile(`${root}dist/sw.js`, worker);
const styles = (await readFile(`${root}public/styles.css`, "utf8")).replace(
	/(\/fonts\/[\w-]+\.woff2)"/g,
	`$1?v=${version}"`,
);
await writeFile(`${root}dist/styles.css`, styles);
const llms = (await readFile(`${root}public/llms.txt`, "utf8")).replace(
	"__DOWNLOADS__",
	links
		.map(({ label, arch, note, url }) => `- ${label} ${arch}（${note}） ${url}`)
		.join("\n"),
);
await writeFile(`${root}dist/llms.txt`, llms);
const manifest = (
	await readFile(`${root}public/site.webmanifest`, "utf8")
).replaceAll("__ASSET_VERSION__", version);
await writeFile(`${root}dist/site.webmanifest`, manifest);
for (const match of html.matchAll(/(?:src|href)="(\/[^"?#]*)/g)) {
	const path = match[1];
	if (path === "/" || path === "/music/") continue;
	await readFile(`${root}dist${path}`);
}
console.log(`Built Capwise website with asset version ${version}.`);
