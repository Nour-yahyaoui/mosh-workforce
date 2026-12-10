// ---- Diagrams: Mermaid rendered, SVG sanitised -----------------------------
// Two kinds of diagram arrive in a reply, and they need opposite handling.
//
//  - **Mermaid** is a source language. The reader describes a flow or a sequence; Mermaid draws
//    it. Nothing is rendered until the reader asks, because the library is 2.5 MB and a reply that
//    mentions a diagram should not cost a page's worth of script to read.
//  - **SVG** is already a drawing, which makes it the only part of a reply that is *markup* rather
//    than text. It is rendered, but only after being rebuilt from an allow-list: model-written
//    script inside an `<svg>` is script, and a reply is not a place to run it.
//
// Both end in the same panel as a produced page, for the same reason: a diagram is easier to read
// when it is not squeezed into a column.

const DIAGRAM = {
  /// The pinned library's URL, substituted from `vendor_assets::MERMAID_PATH` when the page is
  /// built. One constant, so the route that serves the file and the script that asks for it cannot
  /// disagree about the path.
  lib: '__MERMAID_LIB__',
  loading: false,
  loaded: false,
  failed: false,
  nextId: 0,
};

/// Elements an `<svg>` from a reply may keep. Anything not named here is dropped, and the
/// attributes are filtered per element below.
const SVG_ELEMENTS = new Set([
  'svg', 'g', 'title', 'desc', 'defs', 'lineargradient', 'radialgradient', 'stop',
  'rect', 'circle', 'ellipse', 'line', 'polyline', 'polygon', 'path', 'text', 'tspan',
  'marker', 'clippath', 'mask', 'pattern', 'use', 'symbol',
]);

/// Attributes that are geometry or presentation. `on*` handlers, `href` with a script URL, and
/// `style` with an expression all fail this test, which is the point: an allow-list cannot be
/// tricked by a new event name.
const SVG_ATTRIBUTES = new Set([
  'viewbox', 'width', 'height', 'x', 'y', 'x1', 'y1', 'x2', 'y2', 'cx', 'cy', 'r', 'rx', 'ry',
  'd', 'points', 'transform', 'fill', 'stroke', 'stroke-width', 'stroke-linecap',
  'stroke-linejoin', 'stroke-dasharray', 'opacity', 'fill-opacity', 'stroke-opacity',
  'font-family', 'font-size', 'font-weight', 'text-anchor', 'dominant-baseline', 'id', 'class',
  'offset', 'stop-color', 'stop-opacity', 'gradientunits', 'gradienttransform', 'markerwidth',
  'markerheight', 'refx', 'refy', 'orient', 'markerunits', 'preserveaspectratio', 'role',
]);

/// Rebuild an SVG string from the allow-list, or return `null` when there is nothing safe left.
///
/// Parsed with `DOMParser` rather than inserted and cleaned afterwards: cleaning after insertion
/// means the browser has already seen the markup, and an `<img onerror>` fires before any cleanup
/// runs.
function sanitizeSvg(source) {
  const parsed = new DOMParser().parseFromString(String(source || ''), 'image/svg+xml');
  if (parsed.querySelector('parsererror')) return null;
  const root = parsed.documentElement;
  if (!root || root.nodeName.toLowerCase() !== 'svg') return null;
  const clean = rebuildSvg(root);
  return clean ? new XMLSerializer().serializeToString(clean) : null;
}

function rebuildSvg(node) {
  const tag = node.nodeName.toLowerCase();
  if (!SVG_ELEMENTS.has(tag)) return null;
  // `use` and `symbol` reference ids inside the document; an external `href` is how an SVG points
  // at another file, and that is the one reference a reply has no reason to make.
  if (node.hasAttribute('href') && !String(node.getAttribute('href')).startsWith('#')) return null;
  const clean = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const attribute of Array.from(node.attributes || [])) {
    const name = attribute.name.toLowerCase();
    if (!SVG_ATTRIBUTES.has(name)) continue;
    // A `style` attribute is not in the list at all, but the check costs one line and stops a
    // future edit from reintroducing it by name alone.
    if (name === 'style' || /^on/.test(name)) continue;
    clean.setAttribute(name, attribute.value);
  }
  for (const child of Array.from(node.childNodes || [])) {
    if (child.nodeType === 3) {
      clean.appendChild(document.createTextNode(child.nodeValue));
      continue;
    }
    if (child.nodeType !== 1) continue;
    const rebuilt = rebuildSvg(child);
    if (rebuilt) clean.appendChild(rebuilt);
  }
  return clean;
}

/// Does this fence hold an SVG document? A fence labelled `svg`, or an unlabelled one whose body
/// starts with `<svg`, which is how a model usually writes it.
function isSvgFence(language, body) {
  const lang = String(language || '').toLowerCase();
  if (lang === 'svg') return true;
  return lang === '' && /^\s*(<\?xml[^>]*\?>\s*)?<svg[\s>]/i.test(String(body || ''));
}

/// The source a Mermaid fence holds. Mermaid's own header line names the diagram kind and is what
/// a reader recognises, so the label comes from it rather than from a second fence field.
function mermaidKind(body) {
  const first = String(body || '').trim().split(/\s+/)[0] || '';
  const kinds = {
    graph: 'flowchart', flowchart: 'flowchart', sequencediagram: 'sequence', classdiagram: 'class',
    statediagram: 'state', erdiagram: 'entity relationship', gantt: 'gantt', pie: 'pie',
    journey: 'journey', mindmap: 'mind map', timeline: 'timeline', quadrantchart: 'quadrant',
  };
  return kinds[first.toLowerCase()] || 'diagram';
}

/// The block a reply shows in place of a Mermaid fence: the source, and one button that draws it.
///
/// The source is kept visible, not hidden behind the button, because the alternative to rendering a
/// diagram is reading it — and a reader who does not want to load 2.5 MB should still be able to
/// see what the model wrote.
function mermaidBlock(body, index) {
  const id = `mermaid-${index}`;
  const kind = mermaidKind(body);
  return `<div class="diagram" data-diagram="mermaid" data-diagram-id="${attr(id)}">
    <div class="diagram-head">
      <span class="diagram-kind">${esc(runText('diagram.kind', { kind }))}</span>
      <button type="button" class="code-action" data-draw-diagram="${attr(id)}"
        title="${attr(runText('diagram.draw_hint'))}">${esc(runText('diagram.draw'))}</button>
    </div>
    <pre class="diagram-source" tabindex="0" aria-label="${attr(runText('diagram.source'))}"><code>${esc(body)}</code></pre>
    <div class="diagram-canvas" id="${attr(id)}-canvas" hidden></div>
    <textarea class="diagram-raw" id="${attr(id)}-raw" hidden aria-hidden="true">${esc(body)}</textarea>
  </div>`;
}

/// The block an SVG fence shows: the drawing, or the source when it cannot be safely rebuilt. An
/// SVG that fails the allow-list is shown as text rather than dropped — a reader is better served
/// by something a model wrote than by a blank space where a diagram was.
function svgBlock(body) {
  const clean = sanitizeSvg(body);
  if (!clean) {
    return `<div class="diagram" data-diagram="svg-refused">
      <div class="diagram-head"><span class="diagram-kind">${esc(runText('diagram.refused'))}</span></div>
      <pre class="diagram-source" tabindex="0"><code>${esc(body)}</code></pre>
    </div>`;
  }
  return `<div class="diagram" data-diagram="svg">
    <div class="diagram-head">
      <span class="diagram-kind">${esc(runText('diagram.kind', { kind: 'SVG' }))}</span>
      <button type="button" class="code-action" data-open-svg="1">${esc(runText('diagram.open'))}</button>
    </div>
    <div class="diagram-canvas diagram-static">${clean}</div>
  </div>`;
}

/// The vendored library, fetched once and only when a reader presses Draw.
///
/// It is a `<script>` in the page rather than in the template so that a conversation with no
/// diagrams downloads none of it. `mermaid.initialize` is called with `securityLevel: 'strict'`:
/// Mermaid then sanitises its own labels, which matters because the labels are model-written.
async function loadMermaid() {
  if (DIAGRAM.loaded) return true;
  if (DIAGRAM.loading) return DIAGRAM.ready;
  DIAGRAM.loading = true;
  DIAGRAM.ready = new Promise((resolve) => {
    const script = document.createElement('script');
    script.src = DIAGRAM.lib;
    script.onload = () => {
      if (typeof window.mermaid === 'undefined') {
        DIAGRAM.failed = true;
        resolve(false);
        return;
      }
      window.mermaid.initialize({ startOnLoad: false, securityLevel: 'strict', theme: currentMermaidTheme() });
      DIAGRAM.loaded = true;
      resolve(true);
    };
    script.onerror = () => {
      DIAGRAM.failed = true;
      resolve(false);
    };
    document.head.appendChild(script);
  });
  return DIAGRAM.ready;
}

/// Mermaid draws in its own palette, so its theme has to follow the page's. Called before each
/// render because a reader can switch the page theme between two diagrams.
function currentMermaidTheme() {
  return document.documentElement.dataset.theme === 'light' ? 'default' : 'dark';
}

/// Draw one block's diagram into its canvas. Failure puts the message under the source rather than
/// replacing it: a diagram that will not parse is a fact about the source, and the source is still
/// the answer.
async function drawDiagram(id) {
  const block = document.querySelector(`[data-diagram-id="${CSS.escape(id)}"]`);
  if (!block) return;
  const canvas = block.querySelector('.diagram-canvas');
  const raw = block.querySelector('.diagram-raw');
  const button = block.querySelector('[data-draw-diagram]');
  if (!canvas || !raw) return;
  if (button) button.disabled = true;
  const ok = await loadMermaid();
  if (!ok) {
    if (button) { button.disabled = false; button.hidden = true; }
    canvas.hidden = false;
    canvas.innerHTML = `<p class="diagram-problem">${esc(runText('diagram.unavailable'))}</p>`;
    return;
  }
  try {
    const { svg } = await window.mermaid.render(`m-${DIAGRAM.nextId++}`, raw.value);
    // Mermaid's output is generated by the library from source it has sanitised; it is inserted
    // as markup because that is what a drawing is.
    canvas.innerHTML = svg;
    canvas.hidden = false;
    if (button) button.hidden = true;
  } catch (error) {
    canvas.hidden = false;
    canvas.innerHTML = `<p class="diagram-problem">${esc(runText('diagram.syntax'))}</p>`;
    if (button) button.disabled = false;
  }
}

/// Open a static SVG in the preview panel. The panel takes a URL for a page; for a drawing there is
/// no file, so the clean markup is turned into a blob document — sandboxed like every other preview
/// and with no script of its own.
function openSvgInPanel(svgMarkup) {
  const panel = document.getElementById('preview-panel');
  if (!panel) return;
  const document_ = `<!doctype html><meta charset="utf-8"><style>
    html,body{margin:0;height:100%;display:grid;place-items:center;background:#fff}
    svg{max-width:100%;max-height:100%;height:auto}
  </style>${svgMarkup}`;
  const url = URL.createObjectURL(new Blob([document_], { type: 'text/html' }));
  openPreviewUrl(url, runText('diagram.title'));
}
