(function () {
  var d = document;
  var reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  /* menu mobile */
  var btn = d.querySelector('.menu'), nav = d.getElementById('nav');
  function closeMenu() { nav.classList.remove('open'); btn.setAttribute('aria-expanded', 'false'); }
  if (btn && nav) {
    btn.addEventListener('click', function () {
      var open = nav.classList.toggle('open');
      btn.setAttribute('aria-expanded', open ? 'true' : 'false');
    });
    d.addEventListener('keydown', function (e) {
      if (e.key === 'Escape' && nav.classList.contains('open')) { closeMenu(); btn.focus(); }
    });
  }

  /* garis dan baris proyek muncul saat terlihat */
  var els = d.querySelectorAll('[data-reveal]');
  if ('IntersectionObserver' in window && !reduce) {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (en) {
        if (en.isIntersecting) { en.target.classList.add('in'); io.unobserve(en.target); }
      });
    }, { threshold: 0.2 });
    els.forEach(function (el) { io.observe(el); });
  } else {
    els.forEach(function (el) { el.classList.add('in'); });
  }

  /* transisi keluar halaman */
  if (!reduce) {
    d.addEventListener('click', function (e) {
      var a = e.target.closest('a[href]');
      if (!a || a.target || e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
      var u = new URL(a.href, location.href);
      if (u.protocol === 'mailto:' || u.origin !== location.origin || u.pathname === location.pathname) return;
      e.preventDefault();
      d.body.classList.add('leave');
      setTimeout(function () { location.href = a.href; }, 240);
    });
    window.addEventListener('pageshow', function (e) {
      if (e.persisted) d.body.classList.remove('leave');
    });
  }

  /* form kontak: tanpa server, membuka aplikasi email dengan pesan siap kirim */
  var f = d.getElementById('form');
  if (f) {
    var st = d.getElementById('status');
    var show = function (cls, msg) { st.className = cls; st.textContent = msg; };
    f.addEventListener('submit', function (e) {
      e.preventDefault();
      var nama = f.elements['nama'], surel = f.elements['surel'], pesan = f.elements['pesan'];
      [nama, surel, pesan].forEach(function (x) { x.removeAttribute('aria-invalid'); });
      var bad = null, msg = '';
      if (!nama.value.trim()) { bad = nama; msg = 'Isi nama Anda.'; }
      else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(surel.value.trim())) { bad = surel; msg = 'Alamat email belum valid. Contoh: nama@domain.com'; }
      else if (pesan.value.trim().length < 10) { bad = pesan; msg = 'Tulis pesan minimal 10 karakter.'; }
      if (bad) { bad.setAttribute('aria-invalid', 'true'); show('err', msg); bad.focus(); return; }
      var to = f.getAttribute('data-to');
      var body = pesan.value.trim() + '\n\nDari: ' + nama.value.trim() + ' (' + surel.value.trim() + ')';
      var url = 'mailto:' + to + '?subject=' + encodeURIComponent('Pesan dari ' + nama.value.trim()) + '&body=' + encodeURIComponent(body);
      show('ok', 'Aplikasi email Anda dibuka dengan pesan siap kirim. Jika tidak terbuka, kirim langsung ke ' + to + '.');
      location.href = url;
    });
  }

  /* pratinjau gambar proyek */
  var lb = d.getElementById('lb');
  if (lb && typeof lb.showModal === 'function') {
    var li = lb.querySelector('img');
    d.addEventListener('click', function (e) {
      var z = e.target.closest('[data-zoom]');
      if (!z) return;
      li.src = z.getAttribute('data-zoom');
      li.alt = z.getAttribute('data-alt') || '';
      lb.showModal();
    });
    lb.addEventListener('click', function (e) {
      if (e.target === lb || e.target.closest('.x')) lb.close();
    });
  }
})();
