import {themes as prismThemes} from 'prism-react-renderer';
const config = {
  title: 'Prometheus Atlas',
  tagline: 'Find the right building blocks. Understand how they fit. Plan with evidence.',
  favicon: 'img/favicon.svg',
  url: process.env.SITE_URL ?? 'https://prometheus-ags.github.io',
  baseUrl: process.env.BASE_URL ?? '/prometheus-atlas/',
  trailingSlash: true,
  onBrokenLinks: 'throw',
  markdown: {mermaid: true, hooks: {onBrokenMarkdownLinks: 'throw'}},
  organizationName: 'Prometheus-AGS',
  projectName: 'prometheus-atlas',
  themes: ['@docusaurus/theme-mermaid'],
  presets: [['classic', {
    docs: {path: '../docs/public', sidebarPath: './sidebars.js', routeBasePath: 'docs'},
    blog: false,
    theme: {customCss: './src/css/custom.css'},
  }]],
  plugins: [['@easyops-cn/docusaurus-search-local', {hashed: true, indexDocs: true, indexBlog: false, docsRouteBasePath: '/docs', docsDir: '../docs/public'}]],
  themeConfig: {
    colorMode: {defaultMode: 'light', respectPrefersColorScheme: true},
    navbar: {
      title: 'Atlas',
      logo: {alt: 'KnowMe', src: 'img/knowme-light.svg', srcDark: 'img/knowme-dark.svg'},
      items: [
        {type: 'docSidebar', sidebarId: 'atlas', label: 'Documentation', position: 'left'},
        {to: '/docs/theory/', label: 'Theory', position: 'left'},
        {to: '/docs/api/', label: 'API', position: 'left'},
        {href: 'https://github.com/Prometheus-AGS/prometheus-atlas', label: 'GitHub', position: 'right'},
      ],
    },
    footer: {style: 'dark', links: [
      {title: 'Explore', items: [{label: 'Get started', to:'/docs/'},{label:'Architecture',to:'/docs/architecture/'},{label:'Verification',to:'/docs/verification/'}]},
      {title: 'Ecosystem',items:[{label:'KnowMe',href:'https://know-me.tools'},{label:'Prometheus Skills',href:'https://github.com/Prometheus-AGS/prometheus-skill-system'},{label:'Universal Agent Runtime',href:'https://github.com/Prometheus-AGS/universal-agent-runtime'}]}
    ], copyright: 'Prometheus Atlas · KnowMe design system'},
    prism: {theme: prismThemes.github, darkTheme: prismThemes.dracula, additionalLanguages:['rust','bash','json']},
    mermaid: {theme: {light: 'neutral', dark: 'dark'}},
  },
};
export default config;
