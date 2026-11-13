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
    for (const id of ["colorScheme", "gradient-preview", "palette-message", "scheme-name"]) {
        nodes.set(id, {style: {}, textContent: ""});
    }
    nodes.set("color-affinity", {value: "any"});
    const previewProperties = {};
    nodes.set("maze-preview", {style: {setProperty(name, value) { previewProperties[name] = value; }}});
    const cells = [];
    nodes.set("maze-cells", {appendChild(cell) { cells.push(cell); }});
    const document = {
        getElementById(id) { return nodes.get(id); },
        createElementNS(namespace, tag) {
            assert.equal(namespace, "http://www.w3.org/2000/svg");
            assert.equal(tag, "polygon");
            return {style: {}, attributes: {}, setAttribute(name, value) { this.attributes[name] = value; }};
        },
    };
    const script = html.match(/<script type="text\/javascript">([\s\S]*?)<\/script>/)[1];
    const context = vm.createContext({document, Math});
    vm.runInContext(script, context);
    return {nodes, cells, previewProperties, context, run: code => vm.runInContext(code, context)};
}

function readPalette(text) {
    return Object.fromEntries(text.split("\n").map(line => {
        const match = line.match(/^(color_\w+) = 0x([0-9a-f]{6})$/);
        assert.ok(match, `Invalid exported color: ${line}`);
        return [match[1], parseInt(match[2], 16)];
    }));
}

function perceptualDistance(a, b) {
    const lab = rgb => {
        const [r, g, b] = [16, 8, 0].map(shift => {
            const value = ((rgb >> shift) & 255) / 255;
            return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
        });
        const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
        const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
        const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
        return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
    };
    const x = lab(a), y = lab(b);
    return Math.hypot(...x.map((value, i) => value - y[i]));
}

function assertPalette(colors) {
    const luminance = rgb => {
        const channels = [16, 8, 0].map(shift => {
            const value = ((rgb >> shift) & 255) / 255;
            return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
    };
    const light = Object.fromEntries(Object.entries(colors).map(([name, value]) => [name, luminance(value)]));
    const ratio = (a, b) => (Math.max(light[a], light[b]) + 0.05) / (Math.min(light[a], light[b]) + 0.05);
    assert.equal(Object.keys(colors).length, 10);
    for (const [name, max] of [["bg", 0.005], ["block", 0.02], ["traversed", 0.05]]) {
        assert.ok(light["color_" + name] <= max, name);
    }
    const order = ["bg", "block", "traversed", "open", "visiting"].map(name => "color_" + name);
    for (let i = 1; i < order.length; i++) assert.ok(light[order[i - 1]] < light[order[i]]);
    for (const [a, b, min] of [
        ["block", "bg", 1.2], ["traversed", "block", 1.3], ["open", "block", 3],
        ["path", "open", 1.5], ["path", "traversed", 1.5], ["visiting", "open", 2],
        ["visiting", "block", 3], ["visiting_peak", "open", 4], ["visiting_peak", "block", 10],
    ]) assert.ok(ratio("color_" + a, "color_" + b) >= min, `${a}/${b}`);
    for (const name of Object.keys(colors).filter(name => name !== "color_visiting_peak")) {
        assert.ok(light.color_visiting_peak > light[name] && ratio("color_visiting_peak", name) >= 2, name);
    }
    for (const name of ["open", "path", "source", "destination", "perimeter"]) {
        assert.ok(perceptualDistance(colors.color_visiting, colors["color_" + name]) >= 0.075, `visiting/${name}`);
    }
    assert.notEqual(colors.color_source, colors.color_destination);
}

test("initial palette matches the bundled default and previews its gradient", () => {
    const g = generator();
    const expected = fs.readFileSync(path.join(root, "assets/scheme/twilight-aurora.toml"), "utf8").trim();
    assert.equal(g.nodes.get("colorScheme").textContent, expected);
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Twilight Aurora");
    assert.match(g.nodes.get("gradient-preview").style.background, /#fff8cc.*#dd9aa5/);
    assertPalette(readPalette(expected));
});

test("manual colors are accepted with warnings and malformed input is rejected", () => {
    const g = generator();
    const before = g.nodes.get("colorScheme").textContent;
    g.nodes.get("back-i").value = "#ffffff";
    g.run("changeColor('back', '#ffffff')");
    assert.equal(g.nodes.get("scheme-name").textContent, "Suggested name: Twilight Aurora (modified)");
    assert.equal(g.nodes.get("back-i").value, "#ffffff");
    assert.equal(g.nodes.get("back-ii").value, "#ffffff");
    assert.notEqual(g.nodes.get("colorScheme").textContent, before);
    assert.match(g.nodes.get("colorScheme").textContent, /color_bg = 0xffffff/);
    assert.match(g.nodes.get("palette-message").textContent, /Warning: Background/);
    assert.equal(g.previewProperties["--back"], "#ffffff");

    g.nodes.get("visp-ii").value = "bad";
    g.run("changeColor('visp', 'bad')");
    assert.equal(g.nodes.get("visp-ii").value, "#fff8cc");
    assert.match(g.nodes.get("palette-message").textContent, /six-digit.*Warning: Background/);

    g.run("changeColor('back', '#070a0d')");
    assert.equal(g.nodes.get("palette-message").textContent, "");
    g.run("changeColor('peri', '#538389')");
    assert.equal(g.nodes.get("palette-message").textContent, "");
    assert.equal(g.previewProperties["--peri"], "#538389");
    assert.match(g.nodes.get("colorScheme").textContent, /color_perimeter = 0x538389/);
    assertPalette(readPalette(g.nodes.get("colorScheme").textContent));
});

test("hexagonal preview shows all colors and a connected animated search", () => {
    const g = generator();
    const names = ["back", "bloc", "open", "visi", "visp", "path", "sour", "dest", "trav", "peri"];
    assert.equal(g.cells.length, 27 * 39);
    for (const name of names) {
        assert.equal(g.previewProperties["--" + name], g.nodes.get(name + "-i").value);
        assert.ok(html.includes(`var(--${name})`), name);
        assert.ok(html.includes(`--swatch: var(--${name})`), name);
    }
    for (const name of names.filter(name => !["back", "peri"].includes(name))) {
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
    g.run("changeColor('visp', '#dd9aa5')");
    assert.match(g.nodes.get("palette-message").textContent, /Warning: Visiting peak/);
    assert.match(g.nodes.get("gradient-preview").style.background, /#dd9aa5.*#dd9aa5/);
    g.run("changeColor('sour', '#4d9f99')");
    assert.match(g.nodes.get("palette-message").textContent, /Warning:/);
    g.run("changeColor('visp', '#fff8cc')");
    assert.match(g.nodes.get("palette-message").textContent, /Source and destination/);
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
    const names = ["twilight-aurora", "ocean-night", "ember-night", "violet-night", "forest-night",
        "parchment", "mist-blue", "rose-day", "sage-day"];
    for (const name of names) {
        const text = fs.readFileSync(path.join(root, "assets/scheme", name + ".toml"), "utf8").trim();
        const colors = readPalette(text);
        assertPalette(colors);
        const shortNames = {bg: "back", block: "bloc", open: "open", visiting: "visi", visiting_peak: "visp",
            path: "path", source: "sour", destination: "dest", traversed: "trav", perimeter: "peri"};
        const candidate = Object.fromEntries(Object.entries(colors).map(([key, value]) =>
            [shortNames[key.slice(6)], "#" + value.toString(16).padStart(6, "0")]));
        g.context.candidate = candidate;
        assert.equal(g.run("paletteError(candidate)"), "", name);
    }
});

test("random palettes remain valid, synchronized, and varied", () => {
    const g = generator();
    const palettes = new Set();
    for (let i = 0; i < 100; i++) {
        g.run("randomize_colors()");
        const output = g.nodes.get("colorScheme").textContent;
        palettes.add(output);
        assertPalette(readPalette(output));
        assert.equal(g.nodes.get("palette-message").textContent, "");
        assert.ok(g.nodes.get("gradient-preview").style.background.includes(g.nodes.get("visp-i").value));
        for (const name of ["back", "bloc", "open", "visi", "visp", "path", "sour", "dest", "trav", "peri"]) {
            assert.equal(g.nodes.get(name + "-i").value, g.nodes.get(name + "-ii").value);
        }
    }
    assert.ok(palettes.size > 1);
});

test("harmonious palettes satisfy the rules across the entire hue wheel", () => {
    const g = generator();
    for (let hue = 0; hue < 360; hue++) {
        for (const direction of [-1, 1]) {
            const colors = g.run(`harmoniousPalette(${hue}, ${direction})`);
            g.context.candidate = colors;
            assert.equal(g.run("paletteError(candidate)"), "", `hue ${hue}, direction ${direction}`);
            const fields = {back: "bg", bloc: "block", open: "open", visi: "visiting", visp: "visiting_peak",
                path: "path", sour: "source", dest: "destination", trav: "traversed", peri: "perimeter"};
            const exported = Object.fromEntries(Object.entries(colors).map(([name, value]) =>
                ["color_" + fields[name], parseInt(value.slice(1), 16)]));
            assertPalette(exported);
        }
    }
});

test("generated palettes use distinct visiting and complementary hues across the color wheel", () => {
    const g = generator();
    const hueOf = color => {
        const [r, green, b] = [1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16) / 255);
        const max = Math.max(r, green, b), min = Math.min(r, green, b), delta = max - min;
        if (delta === 0) return 0;
        const sector = max === r ? (green - b) / delta
            : max === green ? (b - r) / delta + 2 : (r - green) / delta + 4;
        return (sector * 60 + 360) % 360;
    };
    const distance = (a, b) => Math.abs(((a - b + 540) % 360) - 180);
    for (let hue = 0; hue < 360; hue += 10) {
        const colors = g.run(`harmoniousPalette(${hue}, 1)`);
        assert.ok(distance(hueOf(colors.open), hueOf(colors.visi)) > 85, `visiting hue ${hue}`);
        assert.ok(distance(hueOf(colors.visi), hueOf(colors.visp)) > 150, `peak hue ${hue}`);
        assert.ok(distance(hueOf(colors.open), hueOf(colors.path)) > 175, `complementary hue ${hue}`);
        assert.ok(distance(hueOf(colors.sour), hueOf(colors.dest)) > 115, `endpoints hue ${hue}`);
    }
});

test("generation reports errors without replacing the current palette", () => {
    const g = generator();
    const before = g.nodes.get("colorScheme").textContent;
    const name = g.nodes.get("scheme-name").textContent;
    g.run("harmoniousPalette = () => ({...defaultColors, back: '#ffffff'})");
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
