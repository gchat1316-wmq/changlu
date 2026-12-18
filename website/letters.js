/**
 * [INPUT]: Three.js、字体像素与片尾局部时间。
 * [OUTPUT]: 把四个文字关键帧插值为可逆的粒子动画。
 * [POS]: 仅在片尾接近屏幕时加载。播放和拖动共用 render。
 * [PROTOCOL]: Update this header on change, then check AGENTS.md
 */
import {
	AdditiveBlending,
	BufferGeometry,
	Float32BufferAttribute,
	OrthographicCamera,
	Points,
	Scene,
	ShaderMaterial,
	WebGLRenderer,
} from "three";

const words = ["Capwise", "自动缩放", "双语字幕", "按字剪辑"];
const count = 58000;
function sample(word) {
	const mask = document.createElement("canvas");
	mask.width = 1500;
	mask.height = 420;
	const ctx = mask.getContext("2d", { willReadFrequently: true });
	ctx.font =
		word === "Capwise" ? "700 336px Inter, sans-serif" : "800 309px sans-serif";
	ctx.textAlign = "center";
	ctx.fillStyle = "white";
	const box = ctx.measureText(word);
	ctx.fillText(
		word,
		750,
		210 + (box.actualBoundingBoxAscent - box.actualBoundingBoxDescent) / 2,
		1430,
	);
	const alpha = ctx.getImageData(0, 0, 1500, 420).data;
	const pixels = [];
	for (let x = 0; x < 1500; x += 2)
		for (let y = 0; y < 420; y += 2)
			if (alpha[4 * (x + 1500 * y) + 3] > 120) pixels.push([x - 750, 210 - y]);
	if (!pixels.length) throw Error("无法读取字体");
	const data = new Float32Array(count * 3);
	for (let i = 0; i < count; i++) {
		const point = pixels[Math.floor((i * pixels.length) / count)];
		data.set([point[0], point[1], Math.sin(i * 34.77)], 3 * i);
	}
	return new Float32BufferAttribute(data, 3);
}
const vertexShader = `
 attribute vec3 target;
 uniform float time,ratio,blend;
 varying vec3 tint;
 varying float energy;
 void main(){
 float seed=position.z;
 float phase=time*6.2831853;
 float u=position.x/1400.+.5;
 float m=smoothstep(0.,1.,clamp(blend*1.4-u*.4,0.,1.));
 float scatter=sin(m*3.14159);
 vec2 p=mix(position.xy,target.xy,m);
 float wave=sin(6.*u-phase*3.+seed*.35)+.4*sin(u*13.+phase*2.);
 float hot=exp(-abs(fract(time*2.)-u)*11.);
 p.y+=wave*(7.+seed*5.+55.*scatter)+scatter*seed*64.;
 p.x+=scatter*seed*74.+seed*hot*14.;
 float z=seed*(scatter*.26+.021)+.036*cos(phase*2.+u*5.);
 p*=1.+z;
 gl_Position=vec4(p.x/769.,p.y/231.,0.,1.);
 gl_PointSize=ratio*(2.25+.7*seed+hot);
 vec3 ice=vec3(.29,.52,1.);
 vec3 violet=vec3(.73,.32,1.);
 vec3 coral=vec3(1.,.27,.42);
 vec3 base=mix(ice,violet,.5+.5*cos(phase*2.+7.*u));
 base=mix(base,coral,smoothstep(.0,1.,sin(u*6.-phase*2.)));
 float shine=smoothstep(-110.,100.,p.y+wave*38.);
 tint=mix(base,vec3(.97,.99,1.),shine*.83+hot*.15);
 energy=.84-.37*scatter+.32*hot;
 }`;
const fragmentShader = `
 varying vec3 tint;
 varying float energy;
 void main(){
 float d=length(gl_PointCoord-.5);
 gl_FragColor=vec4(tint,(1.-smoothstep(.1,.5,d))*energy);
 }`;
export function mount(canvas) {
	const context = canvas.getContext("webgl2", {
		alpha: true,
		powerPreference: "low-power",
	});
	if (!context) return;
	const renderer = new WebGLRenderer({ canvas, context, alpha: true });
	const camera = new OrthographicCamera(-1, 1, 1, -1, 0, 2);
	const scene = new Scene();
	const positions = words.map(sample);
	const geometry = new BufferGeometry();
	const uniforms = {
		time: { value: 0 },
		blend: { value: 0 },
		ratio: { value: 1 },
	};
	const material = new ShaderMaterial({
		uniforms,
		vertexShader,
		fragmentShader,
		transparent: true,
		depthWrite: false,
		blending: AdditiveBlending,
	});
	const points = new Points(geometry, material);
	points.frustumCulled = false;
	scene.add(points);
	let prev = -1;
	let last = 0;
	function render(progress) {
		last = progress;
		const t = progress * words.length;
		const key = Math.floor(t) % words.length;
		if (key !== prev) {
			geometry.setAttribute("position", positions[key]);
			geometry.setAttribute("target", positions[(key + 1) % words.length]);
			prev = key;
		}
		uniforms.time.value = progress;
		uniforms.blend.value = Math.max(0, ((t % 1) - 0.42) / 0.58);
		renderer.render(scene, camera);
	}
	function resize() {
		const w = canvas.parentElement.clientWidth;
		const h = canvas.parentElement.clientHeight;
		const ratio = Math.min(devicePixelRatio, 2, 2400 / w);
		renderer.setPixelRatio(ratio);
		renderer.setSize(w, h, false);
		uniforms.ratio.value = Math.max(0.66, (w * ratio) / 1200);
		render(last);
	}
	resize();
	new ResizeObserver(resize).observe(canvas.parentElement);
	return render;
}
