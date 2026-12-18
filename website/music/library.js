/*
 * [INPUT]: 读取预渲染曲目和用户的搜索词。
 * [OUTPUT]: 筛选曲目，同步试听进度，切歌暂停上一首。
 * [POS]: 配乐库和独立曲目页的浏览器交互。
 * [PROTOCOL]: Update this header on change, then check AGENTS.md
 */
let playing;
const search = document.querySelector("#music-search");
if (search instanceof HTMLInputElement) {
	const list = document.querySelector(".tracks");
	const rows = Array.from(list?.querySelectorAll("article") ?? []);
	const count = document.querySelector("#music-count");
	const empty = document.querySelector("#music-empty");
	search.closest(".tools")?.removeAttribute("hidden");
	search.addEventListener("input", () => {
		const query = search.value.toLowerCase().trim();
		const terms = query.split(/\s+/);
		const matching = [];
		for (const row of rows) {
			const words = row.getAttribute("data-search")?.toLowerCase() ?? "";
			const matches = terms.every((term) => words.includes(term));
			row.toggleAttribute("hidden", !matches);
			if (matches) {
				matching.push(row);
			} else {
				row.querySelector("audio")?.pause();
			}
		}
		if (query) {
			const rank = (row) => {
				const title = row.getAttribute("data-title")?.toLowerCase() ?? "";
				return title === query ? 0 : title.startsWith(query) ? 1 : 2;
			};
			matching.sort((left, right) => rank(left) - rank(right));
		}
		const ordered = query
			? [...matching, ...rows.filter((row) => row.hasAttribute("hidden"))]
			: rows;
		const active = playing?.paused === false ? playing.closest(".track") : null;
		let next = null;
		for (const row of Array.from(ordered).reverse()) {
			if (row !== active && row.nextElementSibling !== next) {
				list?.insertBefore(row, next);
			}
			next = row;
		}
		if (count) count.textContent = `${matching.length} 首配乐`;
		empty?.toggleAttribute("hidden", matching.length !== 0);
	});
}

for (const audio of document.querySelectorAll(".track audio")) {
	const row = audio.closest(".track");
	const button = row?.querySelector(".preview");
	const label = button?.querySelector(".preview-label");

	const title = row?.getAttribute("data-title") ?? "";
	if (!(audio instanceof HTMLAudioElement) || !button || !label) continue;
	button.removeAttribute("hidden");
	audio.hidden = true;
	const seek = document.createElement("input");
	seek.type = "range";
	seek.className = "seek";
	seek.hidden = true;
	seek.min = "0";
	seek.value = "0";
	seek.step = "0.05";
	seek.setAttribute("aria-label", `试听进度 ${title}`);
	button.after(seek);
	audio.addEventListener("loadedmetadata", () => {
		if (Number.isFinite(audio.duration)) seek.max = String(audio.duration);
	});
	audio.addEventListener("timeupdate", () => {
		seek.value = String(audio.currentTime);
	});
	seek.addEventListener("input", () => {
		audio.currentTime = Number(seek.value);
	});

	function show(state) {
		label.textContent = state;
		seek.hidden =
			state !== "暂停" &&
			!(
				state === "试听" &&
				playing === audio &&
				audio.currentTime > 0 &&
				!audio.ended
			);
		button.setAttribute("aria-label", `${state} ${title}`);
		row?.classList.toggle("playing", state === "暂停");
	}
	audio.addEventListener("playing", () => show("暂停"));
	audio.addEventListener("pause", () => {
		if (!audio.error) show("试听");
	});
	audio.addEventListener("ended", () => {
		show("试听");
		seek.hidden = true;
	});
	audio.addEventListener("error", () => show("重试"));
	button.addEventListener("click", async () => {
		if (!audio.paused) {
			audio.pause();
			return;
		}
		if (playing && playing !== audio) {
			playing.pause();
			const lastSeek = playing.closest(".track")?.querySelector(".seek");
			if (lastSeek) lastSeek.hidden = true;
		}
		playing = audio;
		if (audio.error) audio.load();
		show("载入中");
		try {
			await audio.play();
		} catch (error) {
			if (error instanceof DOMException && error.name === "AbortError") {
				show("试听");
				return;
			}
			show("重试");
		}
	});
}
