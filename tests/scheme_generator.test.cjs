const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const root = path.join(__dirname, "..");
const html = fs.readFileSync(path.join(root, "assets/scheme-generator.html"), "utf8");

function generator() {
    const nodes = new Map();
    for (const match of html.matchAll(/<input id="([^"]+)"[^>]*value="([^"]+)"/g)) {
        nodes.set(match[1], {value: match[2], style: {}});
    }
    for (const id of ["colorScheme", "gradient-preview", "heat-preview", "palette-message", "scheme-name"]) {
        nodes.set(id, {style: {}, textContent: ""});
    }
    nodes.set("color-affinity", {value: "any"});
    nodes.set("scheme-kind", {value: "dark"});
    const previewProperties = {};
    nodes.set("maze-preview", {style: {setProperty(name, value) { previewProperties[name] = value; }}});
    const cells = [];
    nodes.set("maze-cells", {appendChild(cell) { cells.push(cell); }});
    const thin = [];
    nodes.set("thin-cells", {appendChild(shape) { thin.push(shape); }});
    const document = {
        getElementById(id) { return nodes.get(id); },
        createElementNS(namespace, tag) {
            assert.equal(namespace, "http://www.w3.org/2000/svg");
            assert.ok(["polygon", "line"].includes(tag), tag);
            return {tag, style: {}, attributes: {}, setAttribute(name, value) { this.attributes[name] = value; }};
        },
    };
    const script = html.match(/<script type="text\/javascript">([\s\S]*?)<\/script>/)[1];
    const context = vm.createContext({document, Math});
    vm.runInContext(script, context);
    return {nodes, cells, thin, previewProperties, context, run: code => vm.runInContext(code, context)};
}

function readPalette(text) {
    return Object.fromEntries(text.split("\n").map(line => {
        const match = line.match(/^(color_\w+) = 0x([0-9a-f]{6})$/);
        assert.ok(match, `Invalid exported color: ${line}`);
        return [match[1], parseInt(match[2], 16)];
    }));
}

const shortNames = {bg: "back", block: "bloc", open: "open", visiting: "visi", visiting_peak: "visp", path: "path",
    source: "sour", destination: "dest", traversed: "trav", perimeter: "peri", mud: "mudd", water: "watr",
    heat_low: "hlow", heat_high: "hhig"};
const names = Object.values(shortNames);

// Every field present, and the generator's rules met. `bundled_schemes_pass_the_contrast_rules`
// in src/gui/themes.rs checks the bundled files against its own copy of the rules.
function assertPalette(colors, g = generator()) {
    assert.deepEqual(Object.keys(colors).sort(), Object.keys(shortNames).map(name => "color_" + name).sort());
    g.context.candidate = Object.fromEntries(Object.entries(colors).map(([key, value]) =>
        [shortNames[key.slice(6)], "#" + value.toString(16).padStart(6, "0")]));
    assert.equal(g.run("paletteError(candidate)"), "");
    return g.run("schemeKind(candidate)");
}

function bundledNames() {
    const source = fs.readFileSync(path.join(root, "src/gui/themes.rs"), "utf8");
    const list = source.match(/const BUNDLED: \[\(&str, &str\); \d+\] = bundled!\(([\s\S]*?)\);/)[1];
    return [...list.matchAll(/"([a-z-]+)"/g)].map(match => match[1]);
}

test("initial palette matches the bundled default and previews its gradient", () => {
    const g = generator();
    const expected = fs.readFileSync(path.join(root, "assets/scheme/twilight-aurora.toml"), "utf8").trim();
    assert.equal(g.nodes.get("colorScheme").textContent, expected);
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Twilight Aurora");
    assert.match(g.nodes.get("gradient-preview").style.background, /#fffcea.*#f4a5c3/);
    assert.match(g.nodes.get("heat-preview").style.background, /#735f97.*#8adbbf/);
    assertPalette(readPalette(expected));
});

test("manual colors are accepted with warnings and malformed input is rejected", () => {
    const g = generator();
    const before = g.nodes.get("colorScheme").textContent;
    g.nodes.get("back-i").value = "#808080";
    g.run("changeColor('back', '#808080')");
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Twilight Aurora (modified)");
    assert.equal(g.nodes.get("back-i").value, "#808080");
    assert.equal(g.nodes.get("back-ii").value, "#808080");
    assert.notEqual(g.nodes.get("colorScheme").textContent, before);
    assert.match(g.nodes.get("colorScheme").textContent, /color_bg = 0x808080/);
    assert.match(g.nodes.get("palette-message").textContent, /Warning: Background/);
    assert.equal(g.previewProperties["--back"], "#808080");

    g.nodes.get("visp-ii").value = "bad";
    g.run("changeColor('visp', 'bad')");
    assert.equal(g.nodes.get("visp-ii").value, "#fffcea");
    assert.match(g.nodes.get("palette-message").textContent, /six-digit.*Warning: Background/);

    g.run("changeColor('back', '#04070a')");
    assert.equal(g.nodes.get("palette-message").textContent, "");
    g.run("changeColor('peri', '#6a7e94')");
    assert.equal(g.nodes.get("palette-message").textContent, "");
    assert.equal(g.previewProperties["--peri"], "#6a7e94");
    assert.match(g.nodes.get("colorScheme").textContent, /color_perimeter = 0x6a7e94/);
    assertPalette(readPalette(g.nodes.get("colorScheme").textContent));
});

test("hexagonal preview shows all colors and a connected animated search", () => {
    const g = generator();
    assert.equal(g.cells.length, 27 * 39);
    for (const name of names) {
        assert.equal(g.previewProperties["--" + name], g.nodes.get(name + "-i").value);
        assert.ok(html.includes(`var(--${name})`) || ["hlow", "hhig"].includes(name), name);
        assert.ok(html.includes(`--swatch: var(--${name})`) || ["hlow", "hhig"].includes(name), name);
    }
    for (const name of names.filter(name => !["back", "peri", "hlow", "hhig"].includes(name))) {
        assert.ok(g.cells.some(cell => cell.attributes.class.split(" ").includes(name)), name);
    }
    const animated = g.cells.filter(cell => cell.attributes.class.includes(" animated"));
    assert.equal(animated.length, 12);
    assert.equal(new Set(animated.map(cell => cell.style.animationDelay)).size, animated.length);
    assert.ok(animated.every(cell => cell.attributes.points.split(" ").length === 6));
    const ordered = [...animated].sort((a, b) => parseFloat(a.style.animationDelay) - parseFloat(b.style.animationDelay));
    const center = cell => {
        const points = cell.attributes.points.split(" ").map(point => point.split(",").map(Number));
        return points.reduce((sum, point) => [sum[0] + point[0] / 6, sum[1] + point[1] / 6], [0, 0]);
    };
    for (let i = 1; i < ordered.length; i++) {
        const [x1, y1] = center(ordered[i - 1]);
        const [x2, y2] = center(ordered[i]);
        assert.ok(Math.hypot(x2 - x1, y2 - y1) < 15, "search moves between neighboring cells");
    }
    assert.match(html, /@media \(prefers-reduced-motion: reduce\)\s*\{\s*\.preview-cell\.animated\s*\{\s*animation:\s*none/);
    g.run("changeColor('visp', '#123456')");
    assert.equal(g.previewProperties["--visp"], "#123456");
    g.run("randomize_colors()");
    for (const name of names) assert.equal(g.previewProperties["--" + name], g.nodes.get(name + "-i").value);
});

test("warnings follow the palette as edits are made and clear on randomization", () => {
    const g = generator();
    g.run("changeColor('visp', '#f4a5c3')");
    assert.match(g.nodes.get("palette-message").textContent, /Warning: Visiting peak/);
    assert.match(g.nodes.get("gradient-preview").style.background, /#f4a5c3.*#f4a5c3/);
    g.run("changeColor('sour', '#64c9e1')");
    assert.match(g.nodes.get("palette-message").textContent, /Warning:/);
    g.run("changeColor('visp', '#fffcea')");
    assert.match(g.nodes.get("palette-message").textContent, /Source should be more distinct from destination/);
    g.run("randomize_colors()");
    assert.equal(g.nodes.get("palette-message").textContent, "");
    assertPalette(readPalette(g.nodes.get("colorScheme").textContent));
});

test("manual colors warn when visiting is perceptually too close to another role", () => {
    const g = generator();
    g.run("changeColor('sour', document.getElementById('visi-i').value)");
    assert.match(g.nodes.get("palette-message").textContent, /Visiting should be more distinct from source/);
    assert.equal(g.nodes.get("sour-i").value, g.nodes.get("visi-i").value);
});

test("bundled palettes satisfy generator rules", () => {
    const g = generator();
    const bundled = bundledNames();
    assert.equal(bundled.length, 16);
    const kinds = {};
    for (const name of bundled) {
        const text = fs.readFileSync(path.join(root, "assets/scheme", name + ".toml"), "utf8").trim();
        (kinds[assertPalette(readPalette(text), g)] ??= []).push(name);
    }
    assert.deepEqual(kinds.light, ["parchment", "mist-blue", "sage-day", "safe-day", "ink"]);
    assert.equal(kinds.dark.length, 11);
    const files = fs.readdirSync(path.join(root, "assets/scheme")).map(file => file.replace(/\.toml$/, ""));
    assert.deepEqual(files.sort(), [...bundled].sort(), "every scheme file is bundled");
});

test("random palettes remain valid, synchronized, and varied", () => {
    const g = generator();
    const palettes = new Set();
    for (let i = 0; i < 100; i++) {
        const kind = i % 2 ? "light" : "dark";
        g.nodes.get("scheme-kind").value = kind;
        g.run("randomize_colors()");
        const output = g.nodes.get("colorScheme").textContent;
        palettes.add(output);
        assert.equal(assertPalette(readPalette(output)), kind);
        assert.match(g.nodes.get("scheme-name").textContent, kind === "light" ? / Day$/ : / Night$/);
        assert.equal(g.nodes.get("palette-message").textContent, "");
        assert.ok(g.nodes.get("gradient-preview").style.background.includes(g.nodes.get("visp-i").value));
        for (const name of names) {
            assert.equal(g.nodes.get(name + "-i").value, g.nodes.get(name + "-ii").value);
        }
    }
    assert.ok(palettes.size > 1);
});

test("harmonious palettes satisfy the rules across the entire hue wheel", () => {
    const g = generator();
    for (const kind of ["dark", "light"]) {
        for (let hue = 0; hue < 360; hue++) {
            for (const direction of [-1, 1]) {
                const colors = g.run(`harmoniousPalette(${hue}, ${direction}, "${kind}")`);
                g.context.candidate = colors;
                assert.equal(g.run("paletteError(candidate)"), "", `${kind} hue ${hue}, direction ${direction}`);
                assert.equal(g.run("schemeKind(candidate)"), kind);
                const fields = Object.fromEntries(Object.entries(shortNames).map(([field, name]) => [name, field]));
                const exported = Object.fromEntries(Object.entries(colors).map(([name, value]) =>
                    ["color_" + fields[name], parseInt(value.slice(1), 16)]));
                assert.equal(assertPalette(exported, g), kind);
            }
        }
    }
});

test("generated palettes spread soft colours around the wheel from the maze's hue", () => {
    const g = generator();
    const lab = color => {
        const [r, green, b] = [1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16) / 255)
            .map(value => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
        const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * green + 0.0514459929 * b);
        const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * green + 0.1073969566 * b);
        const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * green + 0.6299787005 * b);
        return [1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
    };
    const hueOf = color => { const [a, b] = lab(color); return (Math.atan2(b, a) * 180 / Math.PI + 360) % 360; };
    const chromaOf = color => Math.hypot(...lab(color));
    const distance = (a, b) => Math.abs(((a - b + 540) % 360) - 180);
    for (let hue = 0; hue < 360; hue += 10) for (const kind of ["dark", "light"]) {
        const colors = g.run(`harmoniousPalette(${hue}, 1, "${kind}")`);
        const base = g.run(`okHue(${hue})`);
        assert.ok(distance(base, hueOf(colors.visi)) > 90, `visiting hue ${hue}`);
        assert.ok(distance(base, hueOf(colors.path)) > 170, `complementary hue ${hue}`);
        assert.ok(distance(hueOf(colors.sour), hueOf(colors.dest)) > 80, `endpoints hue ${hue}`);
        for (const name of ["visi", "visp", "path", "sour", "dest"]) {
            assert.ok(chromaOf(colors[name]) <= 0.125, `${kind} ${name} is soft at hue ${hue}`);
        }
    }
});

test("generation reports errors without replacing the current palette", () => {
    const g = generator();
    const before = g.nodes.get("colorScheme").textContent;
    const name = g.nodes.get("scheme-name").textContent;
    g.run("harmoniousPalette = () => ({...defaultColors, back: '#808080'})");
    g.run("randomize_colors()");
    assert.equal(g.nodes.get("colorScheme").textContent, before);
    assert.equal(g.nodes.get("scheme-name").textContent, name);
    assert.match(g.nodes.get("palette-message").textContent, /Unable to generate a valid palette: Background/);
});

test("suggested names track generated hues and manual edits", () => {
    const g = generator();
    assert.equal(g.run("suggestedSchemeName(0)"), "Garnet Night");
    assert.equal(g.run("suggestedSchemeName(180)"), "Teal Night");
    assert.equal(g.run("suggestedSchemeName(360)"), "Garnet Night");
    assert.equal(g.run("suggestedSchemeName(180, 'light')"), "Teal Day");
    assert.equal(new Set(Array.from({length: 12}, (_, i) => g.run(`suggestedSchemeName(${i * 30})`))).size, 12);
    g.context.Math = Object.create(Math);
    g.context.Math.random = () => 0.5;
    g.run("randomize_colors()");
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Teal Night");
    g.run("changeColor('open', document.getElementById('open-i').value)");
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Teal Night");
    g.run("changeColor('open', '#ffffff')");
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Teal Night (modified)");
    g.run("changeColor('open', 'invalid')");
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Teal Night (modified)");
    g.run("randomize_colors()");
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Teal Night");
});

test("optional affinity samples the chosen hue family and preserves palette rules", () => {
    const g = generator();
    const ranges = {any: [0, 360], red: [-15, 30], orange: [15, 30], yellow: [45, 30],
        green: [75, 90], cyan: [165, 30], blue: [195, 60], violet: [255, 30], magenta: [285, 60]};
    const before = g.nodes.get("colorScheme").textContent;
    g.nodes.get("color-affinity").value = "blue";
    assert.equal(g.nodes.get("colorScheme").textContent, before);
    g.context.Math = Object.create(Math);
    for (const [family, [start, width]] of Object.entries(ranges)) {
        for (const sample of [0, 0.25, 0.5, 0.75, 0.999999]) {
            g.nodes.get("color-affinity").value = family;
            g.context.Math.random = () => sample;
            g.run("randomize_colors()");
            const hue = (start + sample * width + 360) % 360;
            const expected = g.run(`harmoniousPalette(${hue}, ${sample < 0.5 ? -1 : 1})`);
            assert.equal(g.nodes.get("open-i").value, expected.open, `${family} ${sample}`);
            assert.equal(g.nodes.get("scheme-name").textContent, `Suggested name: ${g.run(`suggestedSchemeName(${hue})`)}`);
            assert.equal(g.nodes.get("palette-message").textContent, "");
            assertPalette(readPalette(g.nodes.get("colorScheme").textContent));
        }
    }
    const last = g.nodes.get("colorScheme").textContent;
    g.nodes.get("color-affinity").value = "invalid";
    g.run("randomize_colors()");
    assert.equal(g.nodes.get("colorScheme").textContent, last);
    assert.match(g.nodes.get("palette-message").textContent, /valid color affinity/);
});
