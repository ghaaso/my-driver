package cc.mydriver.app

/**
 * The owner page makes its export as a Blob and clicks a download link. A WebView cannot save a Blob by itself, so the shell
 * puts this script in every page of the app's own origin before the page's scripts run: it remembers each Blob a page turns into a
 * URL and, when an `<a download>` for it is clicked, sends the bytes to `MDNative.shareFile`, which opens the share sheet. The
 * page's files are not changed.
 */
object ExportHook {
    const val SCRIPT: String = """
(function () {
  if (window.__mdExportHook) return;
  window.__mdExportHook = true;
  var blobs = {};
  var make = URL.createObjectURL.bind(URL);
  URL.createObjectURL = function (b) { var u = make(b); try { blobs[u] = b; } catch (e) {} return u; };
  var click = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    var a = this, name = a.getAttribute('download'), url = a.href;
    if (name === null || !url || url.indexOf('blob:') !== 0 || !window.MDNative || !window.MDNative.shareFile) { return click.apply(a, arguments); }
    var blob = blobs[url];
    if (!blob) { return click.apply(a, arguments); }
    var r = new FileReader();
    r.onload = function () {
      var s = String(r.result), i = s.indexOf(',');
      window.MDNative.shareFile(name || 'my-driver-export', blob.type || 'application/octet-stream', s.substring(i + 1));
    };
    r.readAsDataURL(blob);
  };
})();
"""
}
