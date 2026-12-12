import { esc, nav, footer } from "./ui.mjs";
export const domain = "https://samuelscheit.com";
export function document({
	path = "/",
	section = "Home",
	title,
	description,
	content,
	article = false,
	lang = "en",
	image = "/media/share/home.jpg",
}) {
	const canonical = domain + path;
	const head = title === "Samuel Scheit" ? title : title + " · Samuel Scheit";
	return `<!doctype html>
<html lang="${lang}" id="top">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1">
  <meta name="description" content="${esc(description)}">
  <title>${esc(head)}</title>
  <link rel="canonical" href="${canonical}">
  <link rel="icon" href="/media/brand/personal.svg" type="image/svg+xml">
  <link rel="alternate" type="application/rss+xml" href="/feed.xml" title="Writing by Samuel Scheit">
  <meta property="og:type" content="${article ? "article" : "website"}">
  <meta property="og:site_name" content="Samuel Scheit">
  <meta property="og:url" content="${canonical}">
  <meta property="og:title" content="${esc(head)}">
  <meta property="og:description" content="${esc(description)}">
  <meta property="og:image" content="${domain + image}">
  <meta property="og:image:alt" content="${esc(head)}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:image" content="${domain + image}">
  <link rel="preload" href="/fonts/geist.woff2" as="font" type="font/woff2" crossorigin>
  <script>try{const theme=localStorage.getItem('scheit.theme');if(theme==='dark'||theme==='light')document.documentElement.dataset.theme=theme}catch{}</script>
  <link rel="stylesheet" href="/site.css">
  <noscript><style>
    .stat-options,.stat-more,.stat-year,.theme-toggle,.mobile-nav,.catalog-tools,.contribution-order,[data-copy],.explore-options,.range-label,.election-data>div:first-child{display:none!important}
    .activity-table tr.additional{display:table-row!important}
    @media(max-width:750px){
      .masthead{flex-wrap:wrap;height:auto;margin-top:12px}
      .masthead nav{display:flex;position:static;order:3;gap:18px;width:100%;margin:0;padding:0;box-shadow:none}
      .masthead nav a+a{border:0}
    }
  </style></noscript>
  <script src="/site.js" defer></script>
  ${content.includes("data-activity=") ? '<script src="/activity-client.js" defer></script><script data-activity-source src="/activity-data.js" defer></script>' : ""}
</head>
<body>
  <a href="#main" class="skip">Skip to content</a>
  ${nav(section)}
  <main id="main">${content}</main>
  ${footer()}
</body>
</html>`;
}
