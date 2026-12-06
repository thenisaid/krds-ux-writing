// Characterization only. These excerpts run the untouched original algorithms.
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const root = path.resolve(__dirname, '../../..');
const NAV = require(path.join(root, 'shared/nav-definition.js'));
const archive = fs.readFileSync(path.join(root, 'archive.js'), 'utf8');
const archiveScope = {};
vm.runInNewContext(archive.slice(archive.indexOf('  function parseDerivedGuide'), archive.indexOf('  /* ── 카드 렌더')) + '\nthis.parse = parseDerivedGuide;', archiveScope);
const gridScope = {};
vm.runInNewContext(archive.slice(archive.indexOf('  function escHtml'), archive.indexOf('  /* ── 마크다운 파서')) + archive.slice(archive.indexOf('  var SEV_CLASS'), archive.indexOf('  /* ── 기관별 상태')) + '\nthis.render = function(issues) { var grid={}; renderGrid(issues,grid,null); return grid.innerHTML; };', gridScope);
const full = fs.readFileSync(path.join(root, 'dictionary/full.js'), 'utf8');
function fullScope(data) {
  const scope = { rawData: data, dictBody: {} };
  vm.runInNewContext(full.slice(full.indexOf('  var CAT_META'), full.indexOf('  var entries = buildEntries()')) + full.slice(full.indexOf('  function renderRows'), full.indexOf('  function applyFilters')) + '\nthis.entries=buildEntries; this.rows=function(list){renderRows(list); return dictBody.innerHTML}; this.normalize=normalizeText;', scope);
  return scope;
}
const graph = fs.readFileSync(path.join(__dirname,'reference/term-graph-0.js'),'utf8');
const graphScope = {};
vm.runInNewContext(graph.slice(graph.indexOf('function buildVisNode')), graphScope);
const baseSource = fs.readFileSync(path.join(root,'shared/base-path.js'),'utf8');
function basePaths(context, value) {
  const script = {src: context.scriptSrc || '',getAttribute(name){return name === 'src' ? this.src : null;}};
  const scope = {document:{currentScript:script,getElementsByTagName(){return [script]},querySelectorAll(){return []}},window:{location:{href:context.href || 'https://example.test/index.html'}},URL};
  vm.runInNewContext(baseSource,scope);
  const b=scope.window.KRDSBasePath;
  return {siteRootPath:b.siteRootPath,build:b.buildSitePath(value),relative:b.toSiteRelativePath(value),strip:b.stripDeploymentPrefix(value),normalize:b.normalizeSitePath(value)};
}
module.exports = {NAV,parse:archiveScope.parse,render:gridScope.render,fullScope,graphScope,basePaths};
