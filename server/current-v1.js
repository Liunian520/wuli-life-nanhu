// Version-neutral. Served as a launcher, as the legacy unversioned JS
// aliases, and as a narrowly scoped navigation worker. No asset proxy.
(() => {
  const site = 'https://app.liunianai.cn';
  if (location.origin !== site) return;
  async function latest() {
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), 10000);
    try {
      const response = await fetch('/nanhu-session.php', {
        method:'POST', credentials:'omit', redirect:'error', cache:'no-store',
        signal:ctrl.signal, body:JSON.stringify({op:'version'})
      });
      if (!response.ok) throw Error('Unavailable');
      const {current} = await response.json();
      if (typeof current !== 'string' || !/^[a-f0-9]{16}$/.test(current)) throw Error('Invalid release');
      return site + '/nanhu/' + current + '/';
    } finally { clearTimeout(timer); }
  }
  if (typeof document === 'undefined') {
    self.addEventListener('fetch', event => {
      const request = event.request;
      if (request.mode !== 'navigate' || request.method !== 'GET') return;
      const url = new URL(request.url);
      if (url.origin !== site || !/^\/nanhu(?:\/(?:index\.html)?)?$/.test(url.pathname)) return;
      event.respondWith(latest().then(href => Response.redirect(href,302)).catch(() =>
        new Response('暂时无法获取最新版本，请刷新重试。', {
          status:503,headers:{'Content-Type':'text/plain;charset=utf-8','Cache-Control':'no-store'}
        })));
    });
    return;
  }
  if (window.nanhuLaunching) return;
  window.nanhuLaunching = true;
  const message = document.getElementById('message');
  function start() {
    window.removeEventListener('online', start);
    if (message) message.textContent = '正在打开最新版武理人生…';
    latest().then(href => location.replace(href)).catch(() => {
      const button = document.createElement('button');
      button.textContent = '连接暂时中断，点此重试';
      button.onclick = start;
      window.addEventListener('online', start, {once:true});
      if (message) {
        message.style.pointerEvents = 'auto';
        message.replaceChildren(button);
      } else document.body.append(button);
    });
  }
  start();
})();
