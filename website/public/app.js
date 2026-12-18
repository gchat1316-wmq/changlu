/**
 * [INPUT]: 首页 DOM、媒体查询和可选的 3D 模块。
 * [OUTPUT]: 连接导航、逐句试听和章节跳转、实机回放、试剪对比、灯箱、片尾动画和 CLI 命令复制。
 * [POS]: 官网交互入口。静态下载不依赖此文件。
 * [PROTOCOL]: Update this header on change, then check AGENTS.md
 */
const menu = document.querySelector(".menu");
function showMenu(open) {
	menu.setAttribute("aria-expanded", String(open));
	menu.setAttribute("aria-label", open ? "收起导航" : "展开导航");
	menu.querySelector("use").setAttribute("href", open ? "#i-close" : "#i-menu");
	document.querySelector("#nav").classList.toggle("open", open);
}
menu.addEventListener("click", () => {
	const open = menu.getAttribute("aria-expanded") !== "true";
	showMenu(open);
	if (open) document.querySelector("#nav a").focus({ preventScroll: true });
});
document.querySelector(".site-header").addEventListener("focusout", (event) => {
	if (event.relatedTarget && !event.currentTarget.contains(event.relatedTarget))
		showMenu(false);
});
document.addEventListener("click", (e) => {
	if (!menu.contains(e.target)) showMenu(false);
});
document.addEventListener("keydown", (e) => {
	if (e.key === "Escape" && menu.getAttribute("aria-expanded") === "true") {
		showMenu(false);
		menu.focus();
	}
});
const demo = document.querySelector("#demo");
const video = demo.querySelector("video");
const original = video.src;
function playDemo(at = 0, source = original) {
	if (video.src !== source) video.src = source;
	document.querySelector("#open-video").href = source;

	demo.showModal();
	video.currentTime = at;
	window.umami?.track("watch-demo");
	video.play().catch(() => {
		video.controls = true;
	});
}
for (const link of document.querySelectorAll(
	"#watch,[data-seek],[data-clean]",
)) {
	link.addEventListener("click", (event) => {
		if (event.ctrlKey || event.metaKey || event.shiftKey) return;
		event.preventDefault();
		playDemo(
			Number(link.dataset.seek ?? 0),
			link.hasAttribute("data-clean") ? link.href : original,
		);
	});
}
demo.addEventListener("close", () => {
	if (!demo.open) video.pause();
});

const tours = {
	captions: {
		image: "bilingual",
		description:
			"配置好模型，录完自动识别、校对、翻译。原文和译文可以分开改样式。",
		alt: "灵录编辑器的字幕面板与双语预览",
		action: "看字幕细节",
		detail: "detail",
	},
	zoom: {
		image: "focus",
		description: "根据点击轨迹自动生成 4 段缩放。选中任一段，都能微调倍率。",
		alt: "自动缩放轨道与所选片段的倍率设置",
		action: "看缩放设置",
		detail: "zoom-detail",
	},
	clean: {
		image: "cut",
		description:
			"「嗯、呃、啊」已划掉，画面和声音从 24 秒一起缩短到 21.17 秒。",
		alt: "清理后的转写稿用删除线标出「嗯、呃、啊」，时间线同步缩短",
		action: "看剪前原稿",
	},
	editor: {
		image: "multitrack",
		description:
			"移动音轨对齐画面、音乐和字幕。打开自动闪避，讲解时音乐会变轻。",
		alt: "灵录编辑器与音频、字幕和缩放轨道",
		action: "放大时间线",
		detail: "audio-detail",
	},
	export: {
		image: "export",
		description:
			"调整分辨率、帧率和画质，导出 MP4 或 GIF。也能用 CLI 批量处理。",
		alt: "灵录的导出设置与成片预览",
		action: "播放成片",
	},
};
const reduced = matchMedia("(prefers-reduced-motion: reduce)");
const tabs = [...document.querySelectorAll("[data-tour]")];
const image = document.querySelector("#tour-image");
const assetTag = new URL(image.src).search;
const action = document.querySelector("#tour-action");
const description = document.querySelector("#tour-description");
const panel = document.querySelector("#tour-panel");

// ==== 工作台实录 ====
const preview = document.querySelector("#walkthrough");
const toggle = document.querySelector("#preview-toggle");
let inView = false;
let autoplay = !reduced.matches && !navigator.connection?.saveData;
function indicatePlayback() {
	const paused = preview.paused;
	toggle.setAttribute("aria-label", paused ? "播放实机回放" : "暂停实机回放");
	toggle
		.querySelector("use")
		.setAttribute("href", paused ? "#i-play" : "#i-pause");
}
function syncPreview() {
	const active =
		panel.getAttribute("aria-labelledby") === "tour-tab-captions" &&
		!image.className &&
		!preview.error;
	toggle.hidden = !active;
	preview.hidden = !active || preview.readyState < 2;
	if (
		active &&
		inView &&
		autoplay &&
		!document.hidden &&
		!document.querySelector("dialog[open]")
	) {
		preview.play().catch(indicatePlayback);
	} else preview.pause();
}
if ("IntersectionObserver" in window)
	new IntersectionObserver(([entry]) => {
		inView = entry.isIntersecting;
		syncPreview();
	}).observe(image);
else inView = true;
toggle.addEventListener("click", () => {
	autoplay = preview.paused;
	syncPreview();
});
preview.addEventListener("playing", () => {
	preview.hidden = toggle.hidden;
	indicatePlayback();
});
preview.addEventListener("pause", indicatePlayback);
preview.addEventListener("error", syncPreview);
document.addEventListener("visibilitychange", syncPreview);
reduced.addEventListener("change", () => {
	autoplay = false;
	syncPreview();
});
const dialogs = new MutationObserver(syncPreview);
for (const modal of document.querySelectorAll("dialog"))
	dialogs.observe(modal, { attributeFilter: ["open"] });

function selectTour(tab, update = true) {
	const tour = tours[tab.dataset.tour];
	if (!tour) return;
	for (const item of tabs) {
		const selected = item === tab;
		item.setAttribute("aria-selected", String(selected));
		item.tabIndex = selected ? 0 : -1;
	}
	if (update) {
		const url = new URL(location.href);
		url.searchParams.set("view", tab.dataset.tour);
		history.replaceState(null, "", url);
	}
	if (update && !reduced.matches)
		panel.animate(
			[
				{ opacity: 0.7, transform: "translateY(6px)" },
				{ opacity: 1, transform: "none" },
			],
			{ duration: 320, easing: "ease-out" },
		);
	image.className = "";
	image.src = `/assets/${tour.image}.webp${assetTag}`;
	image.alt = tour.alt;
	action.textContent = tour.action;
	action.hidden = false;
	action.setAttribute("aria-pressed", "false");
	description.textContent = tour.description;
	panel.setAttribute("aria-labelledby", tab.id);
	syncPreview();
}

const initial = new URLSearchParams(location.search).get("view");
selectTour(tabs.find((tab) => tab.dataset.tour === initial) ?? tabs[0], false);
action.addEventListener("click", () => {
	const id = tabs.find((tab) => tab.getAttribute("aria-selected") === "true")
		.dataset.tour;
	if (id === "export") {
		playDemo();
		return;
	}
	const tour = tours[id];
	const changed = action.getAttribute("aria-pressed") !== "true";
	action.setAttribute("aria-pressed", String(changed));
	if (id === "clean") {
		image.src = `/assets/${changed ? "fillers" : tour.image}.webp${assetTag}`;
		image.alt = changed ? "清理前，灵录用黄色高亮三处口水词" : tour.alt;
		action.textContent = changed ? "看剪后效果" : tour.action;
		description.textContent = changed
			? "原片 24 秒，黄色高亮的是建议剪掉的三处口水词。"
			: tour.description;
	} else {
		image.classList.toggle(tour.detail, changed);
		syncPreview();
		action.textContent = changed ? "返回全图" : tour.action;
	}
});
for (const [index, tab] of tabs.entries()) {
	tab.addEventListener("click", () => selectTour(tab));
	tab.addEventListener("keydown", (event) => {
		let next;
		if (event.key === "ArrowRight") next = (index + 1) % tabs.length;
		if (event.key === "ArrowLeft")
			next = (index + tabs.length - 1) % tabs.length;
		if (event.key === "Home") next = 0;
		if (event.key === "End") next = tabs.length - 1;
		if (next === undefined) return;
		event.preventDefault();
		selectTour(tabs[next]);
		tabs[next].focus();
	});
}

image.addEventListener("click", () =>
	document.querySelector("#enlarge-screenshot").click(),
);
const supportDialog = document.querySelector("#support-dialog");
const supportTitle = document.querySelector("#support-title");
const supportImage = document.querySelector("#support-image");
const supportDescription = document.querySelector("#support-description");
for (const button of document.querySelectorAll("[data-modal]")) {
	button.addEventListener("click", () => {
		const reward = button.dataset.modal === "reward";
		supportTitle.textContent = reward
			? "喜欢灵录，请我喝杯咖啡"
			: "关注向阳乔木";
		supportImage.src = reward
			? "/assets/reward-qr.png"
			: "/assets/follow-qr.jpg";
		supportImage.alt = reward
			? "向阳乔木打赏二维码"
			: "向阳乔木推荐看公众号二维码";
		supportDescription.textContent = reward
			? "自愿支持，感谢你让开源创作继续。"
			: "微信公众号「向阳乔木推荐看」";
		supportDialog.showModal();
	});
}

// ==== 实机图逐点放大 ====
const viewer = document.querySelector("#image-dialog");
const large = document.querySelector("#large-screenshot");
const zoom = document.querySelector("#zoom");
const area = viewer.querySelector(".zoom-area");
function magnify(enabled, x = 0.5, y = 0.5) {
	viewer.classList.toggle("magnified", enabled);
	zoom.setAttribute("aria-pressed", String(enabled));
	zoom.textContent = enabled ? "适合窗口 －" : "查看细节 ＋";
	area.scrollLeft = area.scrollWidth * x - area.clientWidth / 2;
	area.scrollTop = area.scrollHeight * y - area.clientHeight / 2;
}
const gallery = [...document.querySelectorAll(".story-media img")];
const previous = document.querySelector("#previous-image");
const nextImage = document.querySelector("#next-image");
let currentImage = -1;
function inspect(source) {
	currentImage = gallery.indexOf(source);
	previous.hidden = nextImage.hidden = currentImage < 0;
	document.querySelector("#image-name").textContent =
		currentImage < 0 ? "工作台" : source.nextElementSibling.textContent;
	large.src = source.src;
	large.alt = source.alt;
	if (!viewer.open) viewer.showModal();
	magnify(false);
}
function stepImage(delta) {
	if (currentImage >= 0)
		inspect(gallery[(currentImage + delta + gallery.length) % gallery.length]);
}
previous.addEventListener("click", () => stepImage(-1));
nextImage.addEventListener("click", () => stepImage(1));
viewer.addEventListener("keydown", (event) => {
	if (currentImage < 0 || viewer.classList.contains("magnified")) return;
	if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
		event.preventDefault();
		stepImage(event.key === "ArrowLeft" ? -1 : 1);
	}
});
large.addEventListener("click", (e) =>
	magnify(
		!viewer.classList.contains("magnified"),
		e.offsetX / large.width,
		e.offsetY / large.height,
	),
);
zoom.addEventListener("click", () => {
	// 剪后图的三处删除线位于右侧转写区。
	const enabled = !viewer.classList.contains("magnified");
	if (large.src.includes("/cut.webp")) magnify(enabled, 0.706, 0.33);
	else magnify(enabled);
});
document.querySelector("#enlarge-screenshot").addEventListener("click", () => {
	inspect(image);
});
for (const link of document.querySelectorAll(".story-media")) {
	link.addEventListener("click", (e) => {
		if (e.ctrlKey || e.metaKey || e.shiftKey) return;
		e.preventDefault();
		inspect(link.querySelector("img"));
	});
}
for (const dialog of document.querySelectorAll("dialog")) {
	dialog
		.querySelector("[data-close-dialog]")
		.addEventListener("click", () => dialog.close());
	dialog.addEventListener("click", (event) => {
		if (event.target !== dialog) return;
		const rect = dialog.getBoundingClientRect();
		if (
			event.clientX < rect.left ||
			event.clientX > rect.right ||
			event.clientY < rect.top ||
			event.clientY > rect.bottom
		)
			dialog.close();
	});
}

document.querySelector("#copy-agent").addEventListener("click", async () => {
	const prompt = document.querySelector("#agent-prompt");
	const status = document.querySelector("#copy-status");
	try {
		await navigator.clipboard.writeText(prompt.textContent.trim());
		status.textContent = "已复制，粘贴给你的 Agent 即可。";
	} catch {
		const selection = window.getSelection();
		const range = document.createRange();
		range.selectNodeContents(prompt);
		selection.removeAllRanges();
		selection.addRange(range);
		status.textContent = "浏览器未允许自动复制，提示词已选中，请手动复制。";
	}
});

const presetCard = document.querySelector(".preset-card");
if (
	presetCard &&
	"IntersectionObserver" in window &&
	!matchMedia("(prefers-reduced-motion: reduce)").matches
) {
	const steps = [...presetCard.querySelectorAll(".preset-steps li")];
	presetCard.classList.add("is-armed");
	const observer = new IntersectionObserver(
		(entries) => {
			if (!entries.some((entry) => entry.isIntersecting)) return;
			observer.disconnect();
			steps.forEach((step, index) => {
				setTimeout(() => step.classList.add("is-done"), 250 + index * 260);
			});
			setTimeout(
				() => presetCard.classList.add("is-complete"),
				250 + steps.length * 260,
			);
		},
		{ threshold: 0.45 },
	);
	observer.observe(presetCard);
}

// ==== 片尾时间轴 ====
const outro = document.querySelector(".outro");
const screen = outro.querySelector("canvas");
const scrub = outro.querySelector("#scrub");
const roll = outro.querySelector("#roll");
const counter = outro.querySelector("output");
let playing = !reduced.matches;
let visible = false;
let last = 0;
let animation = 0;
let draw;
const duration = Number(scrub.max);
const pad = (n) => String(n).padStart(2, "0");
function seek(value) {
	scrub.value = value;
	const clock = `00:${pad(Math.floor(value / 100))}.${Math.floor(value / 10) % 10}`;
	counter.textContent = clock;
	scrub.setAttribute("aria-valuetext", clock);
	draw?.(value / duration);
}
function animate(now) {
	animation = requestAnimationFrame(animate);
	if (now - last < 32) return;
	const delta = Math.min(100, now - last);
	last = now;
	seek((Number(scrub.value) + Math.round(delta / 10)) % duration);
}
function sync() {
	cancelAnimationFrame(animation);
	roll
		.querySelector("use")
		.setAttribute("href", playing ? "#i-pause" : "#i-play");
	roll.setAttribute("aria-label", playing ? "暂停片尾" : "播放片尾");
	if (draw && visible && playing && !document.hidden && !screen.hidden) {
		last = performance.now();
		animation = requestAnimationFrame(animate);
	}
}
function stop() {
	playing = false;
	sync();
}
scrub.addEventListener("input", () => {
	stop();
	seek(Number(scrub.value));
});
scrub.addEventListener("pointerdown", stop);
roll.addEventListener("click", () => {
	playing = !playing;
	sync();
});
outro.querySelector(".ruler").addEventListener("pointermove", (e) => {
	if (e.pointerType !== "mouse" || e.buttons || reduced.matches) return;
	const box = scrub.getBoundingClientRect();
	stop();
	seek(
		Math.round(
			duration * Math.max(0, Math.min(1, (e.clientX - box.left) / box.width)),
		),
	);
});
reduced.addEventListener("change", stop);
document.addEventListener("visibilitychange", sync);
screen.addEventListener("webglcontextlost", (e) => {
	e.preventDefault();
	screen.hidden = true;
	roll.parentElement.hidden = true;
	sync();
});
screen.addEventListener("webglcontextrestored", () => {
	screen.hidden = false;
	roll.parentElement.hidden = false;
	seek(Number(scrub.value));
	sync();
});
if (
	window.WebGL2RenderingContext &&
	!navigator.connection?.saveData &&
	"IntersectionObserver" in window
) {
	const init = new IntersectionObserver(
		async ([entry]) => {
			if (!entry.isIntersecting) return;
			init.disconnect();
			try {
				const [{ mount }] = await Promise.all([
					import(screen.dataset.scene),
					document.fonts.ready,
				]);
				draw = mount(screen);
				if (!draw) return;
				screen.hidden = false;
				roll.parentElement.hidden = false;
				seek(0);
				new IntersectionObserver(([current]) => {
					visible = current.isIntersecting;
					sync();
				}).observe(screen);
			} catch {
				screen.hidden = true;
				roll.parentElement.hidden = true;
			}
		},
		{ rootMargin: "500px" },
	);
	init.observe(outro);
}

const cli = 'cli=/Applications/Capwise.app/Contents/MacOS/cap-cli\n"$cli" ';
const command = document.querySelector("#command");
const response = document.querySelector("#response");
const status = document.querySelector("#command-status");
const examples = {
	batch: [
		cli +
			"export Studio.cap Second.cap -o videos --fps 30 --resolution 1920x1080 --quality web --force-ffmpeg-decoder",
		"Exported video to videos/Studio.mp4\nExported video to videos/Second.mp4\nExported 2 of 2 projects.",
	],
	inspect: [command.textContent, response.textContent],
	subtitle: [
		cli +
			"project captions export Studio.cap --display-mode bilingual --output lesson.srt",
		`"cueCount": 7,
"displayMode": "bilingual",
"written": true`,
	],
	render: [
		cli +
			"export Studio.cap -o lesson.mp4 --fps 30 --resolution 1920x1080 --quality web",
		"Exported video to lesson.mp4",
	],
};
const options = document.querySelectorAll("[data-command]");
for (const button of options)
	button.addEventListener("click", () => {
		for (const other of options)
			other.setAttribute("aria-pressed", String(other === button));
		[command.textContent, response.textContent] =
			examples[button.dataset.command];
		status.textContent = "";
	});
document.querySelector("#copy-command").addEventListener("click", async () => {
	try {
		await navigator.clipboard.writeText(command.textContent);
		status.textContent = "已复制";
	} catch {
		const range = document.createRange();
		range.selectNodeContents(command);
		const selection = getSelection();
		selection.removeAllRanges();
		selection.addRange(range);
		status.textContent = "已选中，请手动复制";
	}
});
if ("serviceWorker" in navigator && location.protocol === "https:") {
	navigator.serviceWorker.register("/sw.js").catch(() => {});
}
