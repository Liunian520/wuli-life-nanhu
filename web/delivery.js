// The public builder replaces the placeholder. Local single-file builds do
// not contact the admission service and have no separate raid assets.
(() => {
  const phase = document.getElementById('phase');
  const detail = document.getElementById('step');
  const amount = document.getElementById('amount');
  const rail = document.getElementById('rail');
  const fill = document.getElementById('fill');
  const elapsed = document.getElementById('elapsed');
  // Percentages are a weighted startup plan. The detail line reports real
  // transfer sizes or task counts. A slow stage never advances on a timer.
  function show(label, value, note) {
    if (!phase?.isConnected) return;
    if (phase.textContent !== label) phase.textContent = label;
    detail.textContent = note;
    const pct = Math.round(value);
    amount.textContent = pct + '%';
    rail.setAttribute('aria-valuenow', pct);
    fill.style.width = pct + '%';
  }
  window.nanhuBoot = show;
  if (elapsed) {
    const timer = setInterval(() => {
      if (!elapsed.isConnected) return clearInterval(timer);
      if (!document.hidden) elapsed.textContent = (performance.now()/1000).toFixed(1) + ' s';
    }, 200);
  }
  const files = /*PUBLIC_ASSETS*/null;
  if (!files) return;
  const production = location.origin === 'https://app.liunianai.cn';
  const cacheName = 'nanhu-assets-v1';
  const inFlight = new Map();
  const panel = document.getElementById('access');
  const progress = document.getElementById('preload');
  const button = panel.querySelector('button');
  const info = panel.querySelector('span');

  function notice(text, action) {
    panel.hidden = false;
    info.textContent = text;
    button.hidden = !action;
    button.onclick = action || null;
  }

  // A lease belongs to this running page only. No account, cookies, device
  // identifier, or game state is sent. Heartbeats renew an existing seat only.
  const endpoint = '/nanhu-session.php';
  let lease = '', until = 0, active = false, timer, expiry, hiddenTimer, started = false;
  let failures = 0, pending = false, stopped = false;
  const id = () => Array.from(crypto.getRandomValues(new Uint8Array(32)),
    b => b.toString(16).padStart(2, '0')).join('');
  // Check the build on the initial join, before downloading anything.
  // A resume belongs to a running game and must not navigate away.
  const build = location.pathname.match(/^\/nanhu\/([a-f0-9]{16})\/(?:index\.html)?$/)?.[1];
  const body = (op, token) => JSON.stringify({op, token,
    build: op === 'join' && !started ? build : undefined
  });
  function release() {
    clearTimeout(timer);
    clearTimeout(expiry);
    const token = lease;
    lease = '';
    pending = active = false;
    until = 0;
    if (token && production) {
      fetch(endpoint, {method:'POST', body:body('leave', token), credentials:'omit',
        keepalive:true, cache:'no-store'}).catch(() => {});
    }
  }
  function freeze() {
    if (active && started) window.dispatchEvent(new Event('blur'));
    active = false;
  }
  function schedule(seconds) {
    clearTimeout(timer);
    if (document.hidden || stopped) return;
    timer = setTimeout(admit, Math.ceil((seconds + Math.random() * Math.min(seconds / 3, 5)) * 1000));
  }
  async function admit() {
    if (pending || document.hidden || stopped) return;
    clearTimeout(timer);
    if (!production) return enter();
    const start = Date.now();
    const renew = until > start;
    if (!renew) {
      freeze();
      if (started) notice('正在连接南湖校区…');
      else if (panel.hidden) show('正在连接南湖校区…', 1, '正在确认在线名额');
    }
    lease ||= id();
    const token = lease;
    pending = true;
    const ctrl = new AbortController();
    const timeout = setTimeout(() => ctrl.abort(), 12000);
    try {
      const r = await fetch(endpoint, {method:'POST', signal:ctrl.signal, credentials:'omit',
        cache:'no-store', redirect:'error', body:body(renew ? 'beat' : 'join', token)});
      const result = await r.json();
      if (lease !== token) return;
      if (!started && r.ok && result.current) {
        if (!/^[a-f0-9]{16}$/.test(result.current) || result.current === build) throw Error('Invalid release');
        stopped = true;
        lease = '';
        location.replace('/nanhu/' + result.current + '/');
        return;
      }
      if (r.status === 409 || r.status === 429 || r.status === 503) failures = 0;
      if (r.status === 409) {
        until = 0;
        freeze();
        notice('正在重新申请游戏名额…');
        schedule(1);
      } else if (r.status === 429) {
        freeze();
        notice(result.full ? '当前在线人数已满，正在等待空位…' : '进入人数较多，稍后自动重试…');
        schedule(result.full ? 22 : Math.min(30, Math.max(3, result.retry || 3)));
      } else if (r.ok && result.ttl === 120) {
        failures = 0;
        until = start + result.ttl * 1000;
        clearTimeout(expiry);
        expiry = setTimeout(() => {
          freeze();
          notice('正在恢复连接，进度已暂停…');
          admit();
        }, Math.max(1, until - Date.now()));
        schedule(38);
        if (!document.hidden) enter();
      } else if (r.status === 503 && !renew) {
        notice('服务暂忙，稍后自动重试…');
        schedule(Math.max(10, Math.min(60, result.retry || 30)));
      } else throw Error('Busy');
    } catch {
      if (lease !== token) return;
      if (until <= Date.now()) {
        freeze();
        notice('服务暂忙或网络中断，稍后自动重试…');
      }
      schedule(Math.min(60, 8 * 2 ** Math.min(failures++, 3)));
    } finally {
      clearTimeout(timeout);
      if (lease === token) pending = false;
    }
  }
  function visibility() {
    clearTimeout(hiddenTimer);
    if (document.hidden) {
      clearTimeout(timer);
      freeze();
      hiddenTimer = setTimeout(release, 20000);
    } else if (!stopped) {
      if (production && until > Date.now() + 12000) {
        enter();
        schedule(Math.min(38, (until - Date.now()) / 3000));
      } else admit();
    }
  }
  document.addEventListener('visibilitychange', visibility);
  window.addEventListener('pagehide', () => { freeze(); release(); });
  window.addEventListener('pageshow', e => { if (e.persisted) visibility(); });

  async function verify(bytes, expected) {
    const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
    return Array.from(hash, v => v.toString(16).padStart(2,'0')).join('') === expected;
  }
  function report(name, percent) {
    if (name === 'nanhu.wasm') show('正在下载游戏资源', 4 + percent * .57, '正在接收资源分块');
    else {
      progress.hidden = false;
      progress.textContent = (name === 'field.bin' ? '图书馆装备  ' : '奶蛙资源  ') + percent + '%';
    }
  }
  async function network(name, file, retry, signal) {
    const startup = name === 'nanhu.wasm';
    const priority = startup ? 'high' : 'low';
    let received = 0, last = 0, fallback = retry;
    function transfer(count, total) {
      received += count;
      const now = performance.now();
      if (now - last < 60 && received < total) return;
      last = now;
      const mb = n => (n / 1048576).toFixed(1);
      if (total) show(fallback ? '正在下载完整资源' : '正在下载游戏资源',
        4 + 52 * Math.min(1,received/total), mb(received) + ' / ' + mb(total) + ' MB');
    }
    async function part(path) {
      const r = await fetch('./' + path, {signal, priority, credentials:'omit',
        cache:retry ? 'reload' : 'force-cache'});
      if (!r.ok) throw Error('missing resource');
      const full = path === name;
      const total = full ? file.size : file.compressed;
      // Keep immutable compressed packs as browser-managed blobs. Constructing
      // a Blob from an ArrayBuffer would clone every byte of all three parts.
      if (!startup && !full && r.blob) return r.blob();
      if (!startup || !total || !r.body?.getReader) return new Uint8Array(await r.arrayBuffer());
      const reader = r.body.getReader(), chunks = [];
      for (;;) {
        const {value,done} = await reader.read();
        if (done) break;
        if (fallback && !full) { reader.cancel().catch(()=>{}); throw Error('using fallback'); }
        chunks.push(value);
        transfer(value.byteLength,total);
      }
      return new Blob(chunks);
    }
    // Three immutable CDN parts. Do not run the background pack through
    // the foreground progress display, even on a slow connection.
    if (typeof DecompressionStream === 'function' && !retry) {
      try {
        let done = 0;
        const connection = navigator.connection;
        const serial = !startup && (connection?.saveData ||
          ['slow-2g', '2g', '3g'].includes(connection?.effectiveType));
        const load = async path => {
          const bytes = await part(path);
          if (!startup || !file.compressed) report(name, Math.round(90 * ++done / file.parts.length));
          return bytes;
        };
        const parts = [];
        if (serial) {
          for (const path of file.parts) parts.push(await load(path));
        } else parts.push(...await Promise.all(file.parts.map(load)));
        if (startup) show('正在解压游戏资源', 57, '资源下载完成');
        const compressed = new Blob(parts);
        if (file.compressed && compressed.size !== file.compressed) throw Error('short pack');
        // The manifest specifies the exact output length. Bound decompression
        // while writing directly into the final buffer, including on mobile.
        const reader = compressed.stream().pipeThrough(new DecompressionStream('gzip')).getReader();
        const bytes = new Uint8Array(file.size);
        let offset = 0;
        try {
          for (;;) {
            const {value, done} = await reader.read();
            if (done) break;
            if (signal.aborted || value.length > bytes.length - offset) throw Error('invalid pack');
            bytes.set(value, offset);
            offset += value.length;
          }
        } catch (error) {
          reader.cancel().catch(()=>{});
          throw error;
        }
        if (offset !== bytes.length) throw Error('truncated pack');
        if (startup) show('正在校验游戏资源', 60, '解压完成');
        if (bytes.length === file.size && await verify(bytes, file.hash)) return bytes;
      } catch (e) { if (signal.aborted) throw e; }
    }
    fallback = true;
    received = last = 0;
    if (startup) show('正在下载完整资源', 4, '使用原始文件');
    const raw = await part(name);
    const bytes = raw instanceof Blob ? new Uint8Array(await raw.arrayBuffer()) : raw;
    if (startup) show('正在校验游戏资源', 60, '资源下载完成');
    if (bytes.length !== file.size || !await verify(bytes, file.hash)) throw Error('corrupt resource');
    return bytes;
  }
  async function retrieve(name, retry, ready) {
    const file = files[name];
    const key = location.origin + '/nanhu/cache/' + name + '/' + file.hash;
    let store;
    try {
      store = await caches.open(cacheName);
      const hit = !retry && await store.match(key);
      if (hit) {
        if (name === 'nanhu.wasm') show('正在读取本地资源', 32, '使用浏览器缓存');
        const bytes = new Uint8Array(await hit.arrayBuffer());
        if (name === 'nanhu.wasm') show('正在校验本地资源', 60, '使用浏览器缓存');
        if (bytes.length === file.size && await verify(bytes, file.hash)) return bytes;
        await store.delete(key);
      }
    } catch { /* Private browsing and low storage must still allow play. */ }
    report(name, 0);
    const ctrl = new AbortController();
    const timeout = setTimeout(() => ctrl.abort(), 90000);
    let bytes;
    try { bytes = await network(name, file, retry, ctrl.signal); }
    finally { clearTimeout(timeout); }
    // Start compilation during the optional cache write. Keep the cross-tab
    // lock until the write finishes so other pages can reuse this response.
    ready?.(bytes);
    if (store) {
      try {
        await store.put(key, new Response(bytes));
        const old = (await store.keys()).filter(r => r.url.startsWith(key.slice(0,-64)) && r.url !== key);
        for (const entry of old.slice(0,-1)) await store.delete(entry);
      } catch { /* A cache write is optional. */ }
    }
    return bytes;
  }
  function get(name, retry = false, ready) {
    if (!inFlight.has(name)) {
      let running;
      const work = () => running ||= retrieve(name, retry, ready);
      // Storage restrictions may disable Web Locks. Reuse the same promise
      // if the callback ran, so a network error never starts a duplicate.
      const request = Promise.resolve().then(() => navigator.locks?.request
        ? navigator.locks.request('nanhu:' + files[name].hash, work) : work()).catch(work);
      inFlight.set(name, request.finally(() => {
        inFlight.delete(name);
        if (name !== 'nanhu.wasm' && !inFlight.has('raid.bin') && !inFlight.has('field.bin')) progress.hidden = true;
      }));
    }
    return inFlight.get(name);
  }
  let run, deferred, retryWasm = false, reconnects = 0;
  function retryLaunch() {
    window.removeEventListener('online', retryLaunch);
    stopped = false;
    admit();
  }
  // A failed heartbeat normally backs off. Resume promptly after reconnection,
  // without bypassing a full queue or starting a second game.
  window.addEventListener('online', () => {
    reconnects++;
    if (failures && !stopped && !active) admit();
  });
  async function enter() {
    active = true;
    panel.hidden = true;
    if (started) {
      const job = deferred;
      deferred = null;
      job?.();
      return;
    }
    started = true;
    const attempt = reconnects;
    // A scoped worker also recovers old /nanhu/ bookmarks at CDN nodes
    // that have not yet evicted the pre-launcher HTML. No asset caching.
    if (production && build && navigator.serviceWorker) {
      navigator.serviceWorker.register('/nanhu/current-v1.js', {
        scope:'/nanhu/', updateViaCache:'none'
      }).catch(() => {});
    }
    try {
      show('正在检查本地缓存', 3, production ? '在线名额已确认' : '准备游戏资源');
      const bytes = await new Promise((resolve,reject) => {
        get('nanhu.wasm', retryWasm, resolve).then(resolve,reject);
      });
      retryWasm = false;
      show('正在启动游戏引擎', 63, '资源校验完成');
      run(new Response(bytes, {headers:{'Content-Type':'application/wasm'}}));
    } catch {
      release();
      stopped = true;
      started = false;
      // Automatic recovery can still reuse a verified copy from another tab.
      // An explicit retry must bypass corrupt HTTP cache entries.
      const offline = !navigator.onLine;
      // The network can return before a failed fetch settles. Coalesce all
      // online events during this attempt, without looping on a bad asset.
      if (!offline && reconnects !== attempt) return retryLaunch();
      notice(offline ? '网络已断开，联网后将自动重试' : '游戏资源加载失败，请检查网络后重试', () => {
        retryWasm = true;
        retryLaunch();
      });
      window.addEventListener('online', retryLaunch, {once:true});
    }
  }
  window.nanhuDelivery = {
    start(callback) { run = callback; admit(); },
    whenActive(job) {
      if (this.allowed()) job();
      else deferred = job;
    },
    get, allowed: () => active && !document.hidden && (!production || until > Date.now())
  };
})();
