(function () {
  'use strict';

  function initTimelineSwitcher() {
    var buttons = Array.prototype.slice.call(
      document.querySelectorAll('[data-timeline-metric]')
    );
    var panels = Array.prototype.slice.call(
      document.querySelectorAll('[data-timeline-panel]')
    );
    if (!buttons.length || !panels.length) {
      return;
    }

    function activateMetric(metric, moveFocus) {
      buttons.forEach(function (btn) {
        var isMatch = btn.getAttribute('data-timeline-metric') === metric;
        btn.classList.toggle('active', isMatch);
        btn.setAttribute('aria-pressed', isMatch ? 'true' : 'false');
        if (moveFocus && isMatch) {
          btn.focus();
        }
      });

      panels.forEach(function (panel) {
        var isMatch = panel.getAttribute('data-timeline-panel') === metric;
        panel.hidden = !isMatch;
        panel.classList.toggle('active', isMatch);
      });
    }

    buttons.forEach(function (btn, index) {
      btn.addEventListener('click', function () {
        var metric = btn.getAttribute('data-timeline-metric');
        if (metric) {
          activateMetric(metric, false);
        }
      });

      btn.addEventListener('keydown', function (event) {
        if (event.isComposing) {
          return;
        }
        var nextIndex = -1;
        if (event.key === 'ArrowRight') {
          nextIndex = (index + 1) % buttons.length;
        } else if (event.key === 'ArrowLeft') {
          nextIndex = (index - 1 + buttons.length) % buttons.length;
        } else if (event.key === 'Home') {
          nextIndex = 0;
        } else if (event.key === 'End') {
          nextIndex = buttons.length - 1;
        }
        if (nextIndex !== -1) {
          event.preventDefault();
          var targetMetric = buttons[nextIndex].getAttribute('data-timeline-metric');
          if (targetMetric) {
            activateMetric(targetMetric, true);
          }
        }
      });
    });

    var initial = buttons.find(function (btn) {
      return btn.classList.contains('active') || btn.getAttribute('aria-pressed') === 'true';
    }) || buttons[0];
    if (initial) {
      var initialMetric = initial.getAttribute('data-timeline-metric');
      if (initialMetric) {
        activateMetric(initialMetric, false);
      }
    }
  }

  function initEvidenceClaims() {
    var filterButtons = Array.prototype.slice.call(
      document.querySelectorAll('[data-claim-filter]')
    );
    var searchInput = document.querySelector('[data-claim-search]');
    var resetButton = document.querySelector('[data-claim-reset]');
    var cards = Array.prototype.slice.call(
      document.querySelectorAll('.claim-card[data-category]')
    );
    var countEl = document.querySelector('[data-claim-count]');
    var emptyEl = document.querySelector('[data-claim-empty]');

    if (!cards.length && !filterButtons.length && !searchInput) {
      return;
    }

    var activeButton = filterButtons.find(function (btn) {
      return btn.classList.contains('active') || btn.getAttribute('aria-pressed') === 'true';
    });
    var activeCategory = activeButton
      ? activeButton.getAttribute('data-claim-filter') || 'ALL'
      : 'ALL';

    function applyFilter() {
      var query = searchInput ? searchInput.value.trim().toLowerCase() : '';
      var visibleCount = 0;

      cards.forEach(function (card) {
        var category = card.getAttribute('data-category') || '';
        var matchesCategory =
          activeCategory.toUpperCase() === 'ALL' || category === activeCategory;
        var text = (card.textContent || '').toLowerCase();
        var matchesQuery = !query || text.indexOf(query) !== -1;
        var visible = matchesCategory && matchesQuery;

        card.hidden = !visible;
        if (visible) {
          visibleCount += 1;
        }
      });

      if (countEl) {
        countEl.textContent =
          'Showing ' + visibleCount + ' of ' + cards.length + ' claims';
      }
      if (emptyEl) {
        emptyEl.hidden = visibleCount > 0;
      }
    }

    function setCategory(category) {
      activeCategory = category || 'ALL';
      filterButtons.forEach(function (btn) {
        var isMatch = btn.getAttribute('data-claim-filter') === activeCategory;
        btn.classList.toggle('active', isMatch);
        btn.setAttribute('aria-pressed', isMatch ? 'true' : 'false');
      });
      applyFilter();
    }

    filterButtons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        setCategory(btn.getAttribute('data-claim-filter') || 'ALL');
      });
    });

    if (searchInput) {
      searchInput.addEventListener('input', function () {
        applyFilter();
      });
    }

    if (resetButton) {
      resetButton.addEventListener('click', function () {
        if (searchInput) {
          searchInput.value = '';
        }
        setCategory('ALL');
      });
    }

    setCategory(activeCategory);
  }

  function initOmegaChapters() {
    var partButtons = Array.prototype.slice.call(
      document.querySelectorAll('[data-omega-part]')
    );
    var searchInput = document.querySelector('[data-omega-search]');
    var resetButton = document.querySelector('[data-omega-reset]');
    var cards = Array.prototype.slice.call(
      document.querySelectorAll('[data-omega-card][data-part]')
    );
    var countEl = document.querySelector('[data-omega-count]');
    var emptyEl = document.querySelector('[data-omega-empty]');

    if (!cards.length && !partButtons.length && !searchInput) {
      return;
    }

    var activeButton = partButtons.find(function (btn) {
      return btn.classList.contains('active') || btn.getAttribute('aria-pressed') === 'true';
    });
    var activePart = activeButton
      ? activeButton.getAttribute('data-omega-part') || 'ALL'
      : 'ALL';

    function applyFilter() {
      var query = searchInput ? searchInput.value.trim().toLowerCase() : '';
      var visibleCount = 0;

      cards.forEach(function (card) {
        var part = card.getAttribute('data-part') || '';
        var matchesPart =
          activePart.toUpperCase() === 'ALL' || part === activePart;
        var text = (card.textContent || '').toLowerCase();
        var matchesQuery = !query || text.indexOf(query) !== -1;
        var visible = matchesPart && matchesQuery;

        card.hidden = !visible;
        if (visible) {
          visibleCount += 1;
        }
      });

      if (countEl) {
        countEl.textContent =
          'Showing ' + visibleCount + ' of ' + cards.length + ' chapters';
      }
      if (emptyEl) {
        emptyEl.hidden = visibleCount > 0;
      }
    }

    function setPart(part) {
      activePart = part || 'ALL';
      partButtons.forEach(function (btn) {
        var isMatch = btn.getAttribute('data-omega-part') === activePart;
        btn.classList.toggle('active', isMatch);
        btn.setAttribute('aria-pressed', isMatch ? 'true' : 'false');
      });
      applyFilter();
    }

    partButtons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        setPart(btn.getAttribute('data-omega-part') || 'ALL');
      });
    });

    if (searchInput) {
      searchInput.addEventListener('input', function () {
        applyFilter();
      });
    }

    if (resetButton) {
      resetButton.addEventListener('click', function () {
        if (searchInput) {
          searchInput.value = '';
        }
        setPart('ALL');
      });
    }

    setPart(activePart);
  }

  function initSymphonyWorkflow() {
    var buttons = Array.prototype.slice.call(
      document.querySelectorAll('[data-phase-select]')
    );
    var panels = Array.prototype.slice.call(
      document.querySelectorAll('[data-phase-panel]')
    );
    if (!buttons.length || !panels.length) {
      return;
    }

    function activatePhase(phaseId, moveFocus) {
      buttons.forEach(function (btn) {
        var isMatch = btn.getAttribute('data-phase-select') === phaseId;
        btn.classList.toggle('active', isMatch);
        btn.setAttribute('aria-pressed', isMatch ? 'true' : 'false');
        if (moveFocus && isMatch) {
          btn.focus();
        }
      });

      panels.forEach(function (panel) {
        var isMatch = panel.getAttribute('data-phase-panel') === phaseId;
        panel.hidden = !isMatch;
        panel.classList.toggle('active', isMatch);
      });
    }

    buttons.forEach(function (btn, index) {
      btn.addEventListener('click', function () {
        var phaseId = btn.getAttribute('data-phase-select');
        if (phaseId) {
          activatePhase(phaseId, false);
        }
      });

      btn.addEventListener('keydown', function (event) {
        if (event.isComposing) {
          return;
        }
        var nextIndex = -1;
        if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
          nextIndex = (index + 1) % buttons.length;
        } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
          nextIndex = (index - 1 + buttons.length) % buttons.length;
        }
        if (nextIndex !== -1) {
          event.preventDefault();
          var targetId = buttons[nextIndex].getAttribute('data-phase-select');
          if (targetId) {
            activatePhase(targetId, true);
          }
        }
      });
    });

    var initial = buttons.find(function (btn) {
      return btn.classList.contains('active') || btn.getAttribute('aria-pressed') === 'true';
    }) || buttons[0];
    if (initial) {
      var initialPhase = initial.getAttribute('data-phase-select');
      if (initialPhase) {
        activatePhase(initialPhase, false);
      }
    }
  }

  function initSymphonyMap() {
    var buttons = Array.prototype.slice.call(
      document.querySelectorAll('[data-track-select]')
    );
    var panels = Array.prototype.slice.call(
      document.querySelectorAll('[data-track-panel]')
    );
    if (!buttons.length || !panels.length) {
      return;
    }

    function activateTrack(trackId) {
      var normalized = (trackId || 'all').toLowerCase();
      buttons.forEach(function (btn) {
        var btnId = (btn.getAttribute('data-track-select') || '').toLowerCase();
        var isMatch = btnId === normalized;
        btn.classList.toggle('active', isMatch);
        btn.setAttribute('aria-pressed', isMatch ? 'true' : 'false');
      });

      panels.forEach(function (panel) {
        var panelId = (panel.getAttribute('data-track-panel') || '').toLowerCase();
        var isVisible = normalized === 'all' || panelId === normalized;
        panel.hidden = !isVisible;
        panel.classList.toggle('active', normalized !== 'all' && panelId === normalized);
      });
    }

    buttons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        activateTrack(btn.getAttribute('data-track-select') || 'all');
      });
    });

    var initial = buttons.find(function (btn) {
      return btn.classList.contains('active') || btn.getAttribute('aria-pressed') === 'true';
    }) || buttons[0];
    if (initial) {
      activateTrack(initial.getAttribute('data-track-select') || 'all');
    }
  }

  function initAtlasTurnPipeline() {
    var buttons = Array.prototype.slice.call(
      document.querySelectorAll('[data-turn-step]')
    );
    var panels = Array.prototype.slice.call(
      document.querySelectorAll('[data-turn-panel]')
    );
    if (!buttons.length || !panels.length) {
      return;
    }

    function activateStep(stepId, moveFocus) {
      buttons.forEach(function (btn) {
        var isMatch = btn.getAttribute('data-turn-step') === stepId;
        btn.classList.toggle('active', isMatch);
        btn.setAttribute('aria-pressed', isMatch ? 'true' : 'false');
        if (moveFocus && isMatch) {
          btn.focus();
        }
      });

      panels.forEach(function (panel) {
        var isMatch = panel.getAttribute('data-turn-panel') === stepId;
        panel.hidden = !isMatch;
        panel.classList.toggle('active', isMatch);
      });
    }

    buttons.forEach(function (btn, index) {
      btn.addEventListener('click', function () {
        var stepId = btn.getAttribute('data-turn-step');
        if (stepId) {
          activateStep(stepId, false);
        }
      });

      btn.addEventListener('keydown', function (event) {
        if (event.isComposing) {
          return;
        }
        var nextIndex = -1;
        if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
          nextIndex = (index + 1) % buttons.length;
        } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
          nextIndex = (index - 1 + buttons.length) % buttons.length;
        } else if (event.key === 'Home') {
          nextIndex = 0;
        } else if (event.key === 'End') {
          nextIndex = buttons.length - 1;
        }
        if (nextIndex !== -1) {
          event.preventDefault();
          var targetStep = buttons[nextIndex].getAttribute('data-turn-step');
          if (targetStep) {
            activateStep(targetStep, true);
          }
        }
      });
    });

    var initial = buttons.find(function (btn) {
      return btn.classList.contains('active') || btn.getAttribute('aria-pressed') === 'true';
    }) || buttons[0];
    if (initial) {
      var initialStep = initial.getAttribute('data-turn-step');
      if (initialStep) {
        activateStep(initialStep, false);
      }
    }
  }

  function initCopyButtons() {
    var buttons = Array.prototype.slice.call(
      document.querySelectorAll('[data-copy-target]')
    );
    buttons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        var targetId = btn.getAttribute('data-copy-target');
        var el = targetId ? document.getElementById(targetId) : null;
        if (!el) {
          return;
        }
        var text = (el.textContent || '').trim();
        var original = btn.textContent;
        function showCopied() {
          btn.textContent = 'Copied';
          window.setTimeout(function () {
            btn.textContent = original;
          }, 1800);
        }
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text).then(showCopied).catch(function () {});
        } else {
          var ta = document.createElement('textarea');
          ta.value = text;
          ta.setAttribute('readonly', '');
          ta.style.position = 'fixed';
          ta.style.opacity = '0';
          document.body.appendChild(ta);
          ta.select();
          try {
            document.execCommand('copy');
            showCopied();
          } catch (_) {}
          document.body.removeChild(ta);
        }
      });
    });
  }

  function initInterestBanner() {
    var banner = document.getElementById('interest-received-banner');
    if (!banner) {
      return;
    }

    var params = new URLSearchParams(window.location.search);
    if (params.get('received') === '1') {
      banner.hidden = false;
      banner.removeAttribute('hidden');
      if (!banner.hasAttribute('tabindex')) {
        banner.setAttribute('tabindex', '-1');
      }
      banner.focus();
    }

    var form = document.getElementById('interest-form');
    var mailtoLink = document.getElementById('interest-mailto-link');
    var copyBtn = document.getElementById('interest-copy-note');
    var detailEl = document.getElementById('interest-received-detail');
    var lastFormattedNote = '';

    if (copyBtn) {
      copyBtn.addEventListener('click', function () {
        var text = lastFormattedNote || 'To: drake@aienos.com';
        var orig = copyBtn.textContent;
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text).then(function () {
            copyBtn.textContent = 'Copied to Clipboard';
            window.setTimeout(function () {
              copyBtn.textContent = orig;
            }, 1800);
          }).catch(function () {});
        }
      });
    }

    if (form) {
      form.addEventListener('submit', function (ev) {
        ev.preventDefault();
        var honey = document.getElementById('interest-website');
        if (honey && honey.value.trim() !== '') {
          return;
        }
        var name = (document.getElementById('interest-name') || {}).value || '';
        var email = (document.getElementById('interest-email') || {}).value || '';
        var msg = (document.getElementById('interest-message') || {}).value || '';
        var org = (document.getElementById('interest-organization') || {}).value || '';
        var topic = (document.getElementById('interest-topic') || {}).value || '';

        var subject = topic.trim()
          ? 'drakestapleton.com inquiry: ' + topic.trim()
          : 'New inquiry from drakestapleton.com (' + name.trim() + ')';
        var lines = [
          'From: ' + name.trim() + ' <' + email.trim() + '>'
        ];
        if (org.trim()) {
          lines.push('Organization: ' + org.trim());
        }
        if (topic.trim()) {
          lines.push('Topic: ' + topic.trim());
        }
        lines.push('', msg.trim());
        var body = lines.join('\n');
        lastFormattedNote = 'To: drake@aienos.com\nSubject: ' + subject + '\n\n' + body;

        var href =
          'mailto:drake@aienos.com?subject=' +
          encodeURIComponent(subject) +
          '&body=' +
          encodeURIComponent(body);
        if (mailtoLink) {
          mailtoLink.setAttribute('href', href);
        }
        if (detailEl) {
          detailEl.textContent =
            'Prepared a direct email to drake@aienos.com from ' +
            name.trim() +
            '. Use Open in Email App or Copy Formatted Note below (zero third-party relays or trackers).';
        }
        banner.hidden = false;
        banner.removeAttribute('hidden');
        banner.focus();
      });
    }
  }

  function initNavDropdown() {
    var menus = Array.prototype.slice.call(
      document.querySelectorAll('details.nav-more')
    );
    if (!menus.length) {
      return;
    }
    document.addEventListener('click', function (ev) {
      menus.forEach(function (menu) {
        if (menu.open && !menu.contains(ev.target)) {
          menu.open = false;
        }
      });
    });
    document.addEventListener('keydown', function (ev) {
      if (ev.key === 'Escape') {
        menus.forEach(function (menu) {
          if (menu.open) {
            menu.open = false;
            var trigger = menu.querySelector('summary');
            if (trigger) {
              trigger.focus();
            }
          }
        });
      }
    });
  }

  function initPapaStreetlight() {
    var section =
      document.querySelector('.act-celestial-road') ||
      document.getElementById('red-tuttle');
    var toggleBtn = document.getElementById('papa-light-toggle');
    var lampHit = document.getElementById('papa-lamp-hit');
    var noteEl = document.getElementById('papa-light-note');
    var skyCanvas = document.getElementById('red-tuttle-sky');
    var svgScene = document.querySelector('.red-tuttle-scene');

    if (!section && !toggleBtn && !lampHit && !noteEl && !skyCanvas) {
      return;
    }

    var prefersReducedMotion =
      window.matchMedia &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    var hasFinePointer =
      window.matchMedia &&
      window.matchMedia('(pointer: fine)').matches;

    var defaultNote =
      noteEl && (noteEl.textContent || '').trim()
        ? noteEl.textContent.trim()
        : 'Papa paid out of his own pocket to put a streetlight on Red Tuttle so his grandsons would be safe walking in the dark. Real care does not make speeches about safety. It turns a light on so you can see the road yourself.';

    var reflections = [
      defaultNote,
      'I have been poking the box since I was a farm kid on Red Tuttle. Tell me not to touch a switch and the first thing I want to know is what is wired behind the plate, why it hums, and whether it fails safe when somebody pulls it twice.',
      'Autism and ADHD wired me with almost zero tolerance for fake authority. If a credential, a black box, or a polished pitch cannot survive a plain question and a live test, I would rather strip it down to bedrock and rebuild it in daylight.',
      'Love you to the moon and back is our family saying, and it is still the compass behind every system I build. Make the work honest enough that Granny, Papa, Mom, and Dad would be proud to stand beside it.'
    ];

    var buttonLabels = [
      "Pull Papa's Switch (1/4)",
      "Poke the Box Again (2/4)",
      "Keep Pulling the Cord (3/4)",
      "Back Under the Streetlight (4/4)"
    ];

    var lightState = {
      step: 0,
      boost: 0,
      targetBoost: 0,
      surge: 0,
      dawn: 0,
      targetDawn: 0,
      px: 0,
      py: 0,
      targetPx: 0,
      targetPy: 0,
      lampScreenX: 0,
      lampScreenY: 0,
      lampHitRadius: 72
    };

    var pulseTimer = 0;
    var noteTimer = 0;

    function updateToggleButton(step) {
      if (!toggleBtn) {
        return;
      }
      toggleBtn.setAttribute('data-papa-light', String(step));
      toggleBtn.setAttribute('aria-pressed', step % 2 === 1 ? 'true' : 'false');
      var labelSpan = toggleBtn.querySelector('[data-papa-label], .papa-toggle-label');
      var countSpan = toggleBtn.querySelector('[data-papa-count], .papa-toggle-count');
      if (labelSpan || countSpan) {
        if (labelSpan) {
          labelSpan.textContent =
            step === 0
              ? "Pull Papa's Switch"
              : step === 1
                ? 'Poke the Box Again'
                : step === 2
                  ? 'Keep Pulling the Cord'
                  : 'Back to Red Tuttle';
        }
        if (countSpan) {
          countSpan.textContent = (step + 1) + ' / ' + reflections.length;
        }
      } else {
        toggleBtn.textContent = buttonLabels[step] || buttonLabels[0];
      }
    }

    function applyLightStep(step, isUserAction) {
      var idx = ((step % reflections.length) + reflections.length) % reflections.length;
      lightState.step = idx;
      var boosted = idx % 2 === 1 ? 1 : 0;
      lightState.targetBoost = boosted ? 1 : idx === 2 ? 0.45 : 0;

      if (section) {
        section.setAttribute('data-light-step', String(idx));
        section.setAttribute('data-light-boost', boosted ? '1' : '0');
        if (isUserAction && !prefersReducedMotion) {
          section.classList.remove('is-light-pulsing');
          void section.offsetWidth;
          section.classList.add('is-light-pulsing');
          window.clearTimeout(pulseTimer);
          pulseTimer = window.setTimeout(function () {
            section.classList.remove('is-light-pulsing');
          }, 520);
        }
      }

      if (svgScene) {
        svgScene.setAttribute('data-light-step', String(idx));
        svgScene.setAttribute('data-light-boost', boosted ? '1' : '0');
      }

      updateToggleButton(idx);

      if (noteEl) {
        var nextText = reflections[idx];
        if (isUserAction && !prefersReducedMotion) {
          noteEl.classList.add('is-note-switching');
          window.clearTimeout(noteTimer);
          noteTimer = window.setTimeout(function () {
            noteEl.textContent = nextText;
            noteEl.classList.remove('is-note-switching');
          }, 120);
        } else {
          noteEl.textContent = nextText;
        }
      }

      if (isUserAction) {
        lightState.surge = 1.0;
        if (typeof spawnBurstMotes === 'function') {
          spawnBurstMotes();
        }
        if (typeof requestSkyFrame === 'function') {
          requestSkyFrame();
        }
      }
    }

    function cycleStreetlight() {
      applyLightStep(lightState.step + 1, true);
    }

    if (toggleBtn) {
      toggleBtn.addEventListener('click', function () {
        cycleStreetlight();
      });
    }

    if (lampHit) {
      if (!lampHit.hasAttribute('role')) {
        lampHit.setAttribute('role', 'button');
      }
      if (!lampHit.hasAttribute('tabindex')) {
        lampHit.setAttribute('tabindex', '0');
      }
      if (!lampHit.hasAttribute('aria-label')) {
        lampHit.setAttribute(
          'aria-label',
          "Click Papa's streetlight to cycle reflections and warm glow"
        );
      }
      lampHit.style.cursor = 'pointer';
      lampHit.addEventListener('click', function () {
        cycleStreetlight();
      });
      lampHit.addEventListener('keydown', function (ev) {
        if (ev.key === 'Enter' || ev.key === ' ') {
          ev.preventDefault();
          cycleStreetlight();
        }
      });
    }

    // Subtle pointer parallax CSS vars for SVG scene / atmospheric layers
    if (section && hasFinePointer && !prefersReducedMotion) {
      section.addEventListener(
        'pointermove',
        function (ev) {
          var rect = section.getBoundingClientRect();
          if (!rect.width || !rect.height) {
            return;
          }
          var nx = ((ev.clientX - rect.left) / rect.width - 0.5) * 2;
          var ny = ((ev.clientY - rect.top) / rect.height - 0.5) * 2;
          lightState.targetPx = Math.max(-1, Math.min(1, nx));
          lightState.targetPy = Math.max(-1, Math.min(1, ny));
          if (svgScene) {
            svgScene.style.setProperty('--sky-px', (lightState.targetPx * 6).toFixed(2) + 'px');
            svgScene.style.setProperty('--sky-py', (lightState.targetPy * 4).toFixed(2) + 'px');
          }
          if (typeof requestSkyFrame === 'function') {
            requestSkyFrame();
          }
        },
        { passive: true }
      );
      section.addEventListener('pointerleave', function () {
        lightState.targetPx = 0;
        lightState.targetPy = 0;
        if (svgScene) {
          svgScene.style.setProperty('--sky-px', '0px');
          svgScene.style.setProperty('--sky-py', '0px');
        }
        if (typeof requestSkyFrame === 'function') {
          requestSkyFrame();
        }
      });
    }

    // Full-bleed HiDPI Red Tuttle starry night, Moon, receding road & Papa's streetlight canvas
    var spawnBurstMotes = null;
    var requestSkyFrame = null;

    if (skyCanvas && skyCanvas.getContext) {
      var sctx = skyCanvas.getContext('2d');
      if (sctx) {
        var cw = 1280;
        var ch = 760;
        var dpr = 1;
        var rafId = 0;
        var isVisible = true;
        var simTime = 0;
        var lastTs = 0;

        // Deterministic PRNG so the Tennessee night sky is serene & consistent across resizes
        var seed = 19930516;
        function rand() {
          seed = (seed * 1664525 + 1013904223) >>> 0;
          return seed / 4294967296;
        }

        var starColors = [
          [248, 243, 230], // lunar cream
          [248, 243, 230],
          [214, 231, 255], // pale blue-white
          [251, 214, 152], // warm amber star
          [244, 210, 196]  // faint rose-gold
        ];

        var stars = [];
        for (var si = 0; si < 240; si++) {
          var isHero = si < 10;
          var inBand = si >= 10 && si < 110;
          var sx = rand();
          var sy;
          if (inBand) {
            // Concentrate along gentle diagonal Milky Way band
            var bandCenter = 0.68 - sx * 0.56;
            sy = bandCenter + (rand() - 0.5) * 0.24 + (rand() - 0.5) * 0.14;
          } else {
            sy = rand() * 0.78;
          }
          if (sy < 0.02 || sy > 0.78) {
            sy = rand() * 0.72;
          }
          stars.push({
            x: sx,
            y: sy,
            r: isHero ? 1.5 + rand() * 1.1 : 0.45 + rand() * 1.05,
            baseAlpha: isHero ? 0.78 + rand() * 0.2 : 0.24 + rand() * 0.55,
            speed: 0.45 + rand() * 1.05,
            phase: rand() * Math.PI * 2,
            depth: isHero ? 1.0 : 0.35 + rand() * 0.65,
            color: starColors[Math.floor(rand() * starColors.length)],
            hero: isHero
          });
        }

        // Fireflies & warm sodium dust motes near the grass & light cone
        var fireflies = [];
        for (var fi = 0; fi < 22; fi++) {
          fireflies.push({
            x: 0.42 + rand() * 0.54,
            y: 0.54 + rand() * 0.42,
            vx: (rand() - 0.5) * 0.008,
            vy: -0.003 - rand() * 0.006,
            r: 1.1 + rand() * 1.6,
            phase: rand() * Math.PI * 2,
            pulseSpeed: 0.9 + rand() * 1.3,
            inCone: fi < 9
          });
        }

        var burstMotes = [];
        spawnBurstMotes = function () {
          if (prefersReducedMotion) {
            return;
          }
          for (var bi = 0; bi < 6; bi++) {
            var angle = Math.PI * 0.25 + rand() * Math.PI * 0.5;
            burstMotes.push({
              x: lightState.lampScreenX + (rand() - 0.5) * 26,
              y: lightState.lampScreenY + 10 + rand() * 28,
              vx: Math.cos(angle) * (8 + rand() * 18) * (rand() > 0.5 ? 1 : -1),
              vy: 14 + rand() * 26,
              life: 1.0,
              r: 1.2 + rand() * 1.5
            });
          }
        };

        var meteor = {
          active: false,
          cooldown: 4.5,
          x: 0,
          y: 0,
          vx: 0,
          vy: 0,
          life: 0,
          maxLife: 1.15
        };

        function updateDawnTarget() {
          if (!section) {
            return;
          }
          var rect = section.getBoundingClientRect();
          if (rect.height <= 0) {
            return;
          }
          var progress = Math.max(0, Math.min(1, -rect.top / (rect.height * 0.72)));
          lightState.targetDawn = progress;
        }

        function syncSkySize() {
          var host = section || skyCanvas.parentElement || skyCanvas;
          var rect = host.getBoundingClientRect();
          var w = Math.max(300, Math.round(rect.width));
          var h = Math.max(420, Math.round(rect.height));
          var nextDpr = Math.min(window.devicePixelRatio || 1, 2);
          cw = w;
          ch = h;
          dpr = nextDpr;
          var pw = Math.round(w * dpr);
          var ph = Math.round(h * dpr);
          if (skyCanvas.width !== pw || skyCanvas.height !== ph) {
            skyCanvas.width = pw;
            skyCanvas.height = ph;
          }
        }

        function drawSkyFrame(t, dt) {
          var isNarrow = cw < 720;
          var px = lightState.px;
          var py = lightState.py;
          var boost = lightState.boost;
          var surge = lightState.surge;
          var dawn = lightState.dawn;
          var glowPower = 1 + boost * 0.36 + surge * 0.42;

          // Anchor celestial composition above the first-viewport fold on both Desktop (1280x800) & Mobile (390x844)
          var horizonY = isNarrow
            ? Math.min(ch * 0.56, 520)
            : Math.min(ch * 0.72, 575);
          var skyH = Math.max(320, horizonY);

          sctx.save();
          sctx.setTransform(dpr, 0, 0, dpr, 0, 0);

          // 1. Deep Tennessee night sky gradient with subtle scroll-driven dawn glow at lower horizon
          var skyGrad = sctx.createLinearGradient(0, 0, 0, ch);
          skyGrad.addColorStop(0, '#04070f');
          skyGrad.addColorStop(0.42, '#080e1c');
          skyGrad.addColorStop(0.74, '#0f172a');
          skyGrad.addColorStop(1, '#12151f');
          sctx.fillStyle = skyGrad;
          sctx.fillRect(0, 0, cw, ch);

          if (dawn > 0.01) {
            var dawnGrad = sctx.createLinearGradient(0, ch * 0.45, 0, ch);
            dawnGrad.addColorStop(0, 'rgba(234, 138, 76, 0)');
            dawnGrad.addColorStop(0.55, 'rgba(196, 102, 54, ' + (0.22 * dawn).toFixed(3) + ')');
            dawnGrad.addColorStop(0.86, 'rgba(245, 176, 86, ' + (0.34 * dawn).toFixed(3) + ')');
            dawnGrad.addColorStop(1, 'rgba(246, 226, 186, ' + (0.28 * dawn).toFixed(3) + ')');
            sctx.fillStyle = dawnGrad;
            sctx.fillRect(0, ch * 0.42, cw, ch * 0.58);
          }

          // 2. Soft diagonal Milky Way celestial dust band across the above-the-fold sky
          sctx.save();
          var mwPoints = [
            [0.14, 0.78, 0.28],
            [0.36, 0.58, 0.30],
            [0.58, 0.38, 0.28],
            [0.80, 0.20, 0.24]
          ];
          for (var mi = 0; mi < mwPoints.length; mi++) {
            var mx = cw * mwPoints[mi][0] + px * 5;
            var my = skyH * mwPoints[mi][1] + py * 3;
            var mr = Math.max(cw, skyH) * mwPoints[mi][2];
            var mg = sctx.createRadialGradient(mx, my, 0, mx, my, mr);
            mg.addColorStop(0, 'rgba(182, 198, 232, 0.068)');
            mg.addColorStop(0.45, 'rgba(130, 146, 196, 0.034)');
            mg.addColorStop(1, 'rgba(10, 14, 24, 0)');
            sctx.fillStyle = mg;
            sctx.fillRect(0, 0, cw, skyH + 80);
          }
          sctx.restore();

          // 3. Multi-temperature starfield with calm organic twinkling
          var starLimit = isNarrow ? 150 : stars.length;
          for (var i = 0; i < starLimit; i++) {
            var st = stars[i];
            var x = st.x * cw + px * 8 * st.depth;
            var y = (st.y / 0.78) * (skyH * 0.96) + py * 5 * st.depth;
            var tw = prefersReducedMotion
              ? 1
              : 0.64 + 0.36 * Math.sin(t * st.speed + st.phase);
            var alpha = st.baseAlpha * tw * (1 - dawn * 0.35);
            if (alpha <= 0.02) {
              continue;
            }
            var c = st.color;
            sctx.fillStyle =
              'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + alpha.toFixed(3) + ')';
            sctx.beginPath();
            sctx.arc(x, y, st.r, 0, Math.PI * 2);
            sctx.fill();

            if (st.hero && alpha > 0.55) {
              var arm = st.r * (2.6 + tw * 1.4);
              sctx.strokeStyle =
                'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + (alpha * 0.42).toFixed(3) + ')';
              sctx.lineWidth = 0.7;
              sctx.beginPath();
              sctx.moveTo(x - arm, y);
              sctx.lineTo(x + arm, y);
              sctx.moveTo(x, y - arm);
              sctx.lineTo(x, y + arm);
              sctx.stroke();
            }
          }

          // 4. Occasional slow, graceful shooting star
          if (!prefersReducedMotion) {
            if (!meteor.active) {
              meteor.cooldown -= dt;
              if (meteor.cooldown <= 0) {
                meteor.active = true;
                meteor.life = 0;
                meteor.maxLife = 1.05 + Math.random() * 0.45;
                meteor.x = cw * (0.28 + Math.random() * 0.48);
                meteor.y = skyH * (0.08 + Math.random() * 0.28);
                meteor.vx = (190 + Math.random() * 110) * (Math.random() > 0.35 ? -1 : 1);
                meteor.vy = 65 + Math.random() * 55;
                meteor.cooldown = 7.5 + Math.random() * 6.5;
              }
            } else {
              meteor.life += dt;
              var mp = meteor.life / meteor.maxLife;
              if (mp >= 1) {
                meteor.active = false;
              } else {
                var headX = meteor.x + meteor.vx * meteor.life;
                var headY = meteor.y + meteor.vy * meteor.life;
                var tailLen = 0.16;
                var tailX = headX - meteor.vx * tailLen;
                var tailY = headY - meteor.vy * tailLen;
                var fade = Math.sin(mp * Math.PI);
                var mGrad = sctx.createLinearGradient(headX, headY, tailX, tailY);
                mGrad.addColorStop(0, 'rgba(255, 250, 236, ' + (0.85 * fade).toFixed(3) + ')');
                mGrad.addColorStop(0.35, 'rgba(251, 211, 141, ' + (0.45 * fade).toFixed(3) + ')');
                mGrad.addColorStop(1, 'rgba(251, 211, 141, 0)');
                sctx.strokeStyle = mGrad;
                sctx.lineWidth = 1.4;
                sctx.lineCap = 'round';
                sctx.beginPath();
                sctx.moveTo(headX, headY);
                sctx.lineTo(tailX, tailY);
                sctx.stroke();
              }
            }
          }

          // 5. Luminous Moon ("love you to the moon and back") with soft halo & maria detail
          var moonX = cw * (isNarrow ? 0.82 : 0.82) + px * 4.5;
          var moonY = (isNarrow ? Math.min(ch * 0.13, 118) : Math.min(ch * 0.18, 142)) + py * 3.0;
          var moonR = isNarrow ? 26 : Math.min(44, Math.max(32, cw * 0.031));
          var haloBreath = prefersReducedMotion ? 1 : 1 + 0.03 * Math.sin(t * 0.6);

          var moonHalo = sctx.createRadialGradient(
            moonX,
            moonY,
            moonR * 0.68,
            moonX,
            moonY,
            moonR * 5.4 * haloBreath
          );
          moonHalo.addColorStop(0, 'rgba(255, 250, 236, 0.36)');
          moonHalo.addColorStop(0.24, 'rgba(246, 236, 216, 0.16)');
          moonHalo.addColorStop(0.58, 'rgba(184, 200, 228, 0.055)');
          moonHalo.addColorStop(1, 'rgba(8, 14, 28, 0)');
          sctx.fillStyle = moonHalo;
          sctx.beginPath();
          sctx.arc(moonX, moonY, moonR * 5.4 * haloBreath, 0, Math.PI * 2);
          sctx.fill();

          sctx.save();
          sctx.beginPath();
          sctx.arc(moonX, moonY, moonR, 0, Math.PI * 2);
          sctx.clip();

          var discGrad = sctx.createRadialGradient(
            moonX - moonR * 0.25,
            moonY - moonR * 0.28,
            moonR * 0.1,
            moonX,
            moonY,
            moonR * 1.12
          );
          discGrad.addColorStop(0, '#fffef9');
          discGrad.addColorStop(0.68, '#f8f0df');
          discGrad.addColorStop(1, '#dfd2b8');
          sctx.fillStyle = discGrad;
          sctx.fillRect(moonX - moonR, moonY - moonR, moonR * 2, moonR * 2);

          // Subtle painterly lunar maria
          var maria = [
            [-0.26, -0.14, 0.26, 0.20, 0.13],
            [0.14, -0.22, 0.24, 0.18, 0.11],
            [0.24, 0.12, 0.22, 0.25, 0.12],
            [-0.10, 0.26, 0.28, 0.16, 0.09],
            [-0.36, 0.14, 0.15, 0.14, 0.08]
          ];
          for (var k = 0; k < maria.length; k++) {
            var m = maria[k];
            sctx.fillStyle = 'rgba(154, 144, 126, ' + m[4] + ')';
            sctx.beginPath();
            sctx.ellipse(
              moonX + m[0] * moonR,
              moonY + m[1] * moonR,
              m[2] * moonR,
              m[3] * moonR,
              0.3,
              0,
              Math.PI * 2
            );
            sctx.fill();
          }
          sctx.restore();

          // 6. Layered Tennessee ridges & dark treeline silhouette
          // Distant smoky ridge
          sctx.fillStyle = '#0d1423';
          sctx.beginPath();
          sctx.moveTo(0, ch);
          sctx.lineTo(0, horizonY - 12);
          for (var rx = 0; rx <= cw + 40; rx += 40) {
            var rn = rx / cw;
            var ry =
              horizonY -
              14 -
              Math.sin(rn * Math.PI * 2.1 + 0.4) * 18 -
              Math.sin(rn * Math.PI * 5.2) * 7 +
              py * 1.5;
            sctx.lineTo(rx, ry);
          }
          sctx.lineTo(cw, ch);
          sctx.closePath();
          sctx.fill();

          // Near dark pine/oak treeline
          sctx.fillStyle = '#070b13';
          sctx.beginPath();
          sctx.moveTo(0, ch);
          sctx.lineTo(0, horizonY + 8);
          for (var tx = 0; tx <= cw + 14; tx += 14) {
            var tn = tx / cw;
            var roadGap = Math.exp(-Math.pow((tn - (isNarrow ? 0.64 : 0.68)) / 0.11, 2));
            var treeBump =
              (Math.sin(tx * 0.09) * 6 + Math.cos(tx * 0.23) * 4 + 10) * (1 - roadGap * 0.85);
            sctx.lineTo(tx, horizonY + 12 - treeBump + py * 2.2);
          }
          sctx.lineTo(cw, ch);
          sctx.closePath();
          sctx.fill();

          // 7. Ground & receding Red Tuttle country road (framed above the fold, sweeping seamlessly to ch)
          var roadTopY = horizonY + 10;
          var vanishX = cw * (isNarrow ? 0.64 : 0.68) + px * 2;
          var roadSpanH = Math.max(180, ch - roadTopY);
          var refPoolY = isNarrow
            ? Math.min(ch * 0.64, 608)
            : Math.min(ch * 0.82, 668);
          var poolFrac = Math.max(0.25, (refPoolY - roadTopY) / roadSpanH);
          var roadHalfAtPool = isNarrow ? cw * 0.36 : cw * 0.26;
          var roadLeftBottom = vanishX - roadHalfAtPool / poolFrac * 1.05;
          var roadRightBottom = vanishX + roadHalfAtPool / poolFrac * 0.92;

          // Dark country field ground
          var fieldGrad = sctx.createLinearGradient(0, roadTopY, 0, ch);
          fieldGrad.addColorStop(0, '#070a11');
          fieldGrad.addColorStop(1, '#0c0f16');
          sctx.fillStyle = fieldGrad;
          sctx.fillRect(0, roadTopY, cw, ch - roadTopY);

          // Receding country asphalt
          var roadGrad = sctx.createLinearGradient(vanishX, roadTopY, vanishX, ch);
          roadGrad.addColorStop(0, '#101521');
          roadGrad.addColorStop(0.45, '#151a25');
          roadGrad.addColorStop(1, '#1a1f2b');
          sctx.fillStyle = roadGrad;
          sctx.beginPath();
          sctx.moveTo(vanishX - 4, roadTopY);
          sctx.lineTo(vanishX + 5, roadTopY);
          sctx.lineTo(roadRightBottom, ch);
          sctx.lineTo(roadLeftBottom, ch);
          sctx.closePath();
          sctx.fill();

          // Subtle worn centerline receding toward horizon
          sctx.strokeStyle = 'rgba(245, 176, 65, 0.16)';
          sctx.lineWidth = 1.4;
          sctx.setLineDash([7, 11]);
          sctx.beginPath();
          sctx.moveTo(vanishX + 0.5, roadTopY + 4);
          sctx.lineTo((roadLeftBottom + roadRightBottom) * 0.5, ch);
          sctx.stroke();
          sctx.setLineDash([]);

          // Roadside wooden fence posts receding on the left edge of Red Tuttle
          sctx.fillStyle = '#0e131e';
          var fenceBottomY = Math.min(ch, refPoolY + 95);
          for (var fp = 1; fp <= 6; fp++) {
            var ft = Math.pow(fp / 6.3, 1.8);
            var fpy = roadTopY + (fenceBottomY - roadTopY) * ft;
            var fRatio = (fpy - roadTopY) / roadSpanH;
            var fpx = vanishX - 10 + (roadLeftBottom - vanishX - 14) * fRatio;
            var fph = 5 + ft * 24;
            var fpw = 1.5 + ft * 2.8;
            sctx.fillRect(fpx - fpw * 0.5, fpy - fph, fpw, fph);
          }

          // 8. Papa's lone wooden utility pole & sodium-vapor amber streetlight (framed cleanly above the fold)
          var poleBaseX = cw * (isNarrow ? 0.88 : 0.82) + px * 3;
          var poleTopY = isNarrow
            ? Math.min(ch * 0.30, 298)
            : Math.min(ch * 0.37, 304);
          var armReach = isNarrow
            ? Math.min(68, cw * 0.17)
            : Math.min(108, cw * 0.082);
          var lampX = poleBaseX - armReach;
          var lampY = isNarrow
            ? Math.min(ch * 0.33, 322)
            : Math.min(ch * 0.40, 328);
          var poolY = refPoolY;
          var poleBaseY = isNarrow
            ? Math.min(ch * 0.68, poolY + 34)
            : Math.min(ch * 0.86, poolY + 32);

          lightState.lampScreenX = lampX;
          lightState.lampScreenY = lampY;
          lightState.lampHitRadius = isNarrow ? 68 : 88;

          // Warm golden light pool reflected onto the dark asphalt road below
          var poolRx = (isNarrow ? 120 : 220) * (0.94 + boost * 0.16 + surge * 0.12);
          var poolRy = (isNarrow ? 30 : 48) * (0.95 + boost * 0.12);
          var poolGrad = sctx.createRadialGradient(
            lampX - 8,
            poolY,
            6,
            lampX - 8,
            poolY,
            poolRx
          );
          poolGrad.addColorStop(
            0,
            'rgba(255, 214, 128, ' + Math.min(0.48, 0.27 * glowPower).toFixed(3) + ')'
          );
          poolGrad.addColorStop(
            0.42,
            'rgba(245, 158, 11, ' + Math.min(0.28, 0.15 * glowPower).toFixed(3) + ')'
          );
          poolGrad.addColorStop(1, 'rgba(245, 158, 11, 0)');
          sctx.save();
          sctx.translate(lampX - 8, poolY);
          sctx.scale(1, poolRy / poolRx);
          sctx.fillStyle = poolGrad;
          sctx.beginPath();
          sctx.arc(0, 0, poolRx, 0, Math.PI * 2);
          sctx.fill();
          sctx.restore();

          // Volumetric multi-layered sodium-vapor amber cone
          var coneBottomY = Math.min(ch, poolY + (isNarrow ? 76 : 84));
          var coneHalfSpread = (isNarrow ? 130 : 230) * (1 + boost * 0.12 + surge * 0.08);
          var coneGrad = sctx.createLinearGradient(lampX, lampY, lampX, coneBottomY);
          coneGrad.addColorStop(
            0,
            'rgba(255, 224, 146, ' + Math.min(0.56, 0.32 * glowPower).toFixed(3) + ')'
          );
          coneGrad.addColorStop(
            0.28,
            'rgba(245, 176, 65, ' + Math.min(0.32, 0.17 * glowPower).toFixed(3) + ')'
          );
          coneGrad.addColorStop(
            0.72,
            'rgba(217, 119, 6, ' + Math.min(0.14, 0.072 * glowPower).toFixed(3) + ')'
          );
          coneGrad.addColorStop(1, 'rgba(217, 119, 6, 0)');
          sctx.fillStyle = coneGrad;
          sctx.beginPath();
          sctx.moveTo(lampX - 8, lampY + 2);
          sctx.lineTo(lampX + 8, lampY + 2);
          sctx.lineTo(lampX + coneHalfSpread, coneBottomY);
          sctx.lineTo(lampX - coneHalfSpread * 1.12, coneBottomY);
          sctx.closePath();
          sctx.fill();

          // Inner tighter warm beam core
          var innerBottomY = Math.min(ch, poolY + 46);
          var innerGrad = sctx.createLinearGradient(lampX, lampY, lampX, innerBottomY);
          innerGrad.addColorStop(
            0,
            'rgba(255, 244, 206, ' + Math.min(0.66, 0.38 * glowPower).toFixed(3) + ')'
          );
          innerGrad.addColorStop(
            0.48,
            'rgba(251, 191, 36, ' + Math.min(0.24, 0.12 * glowPower).toFixed(3) + ')'
          );
          innerGrad.addColorStop(1, 'rgba(251, 191, 36, 0)');
          sctx.fillStyle = innerGrad;
          sctx.beginPath();
          sctx.moveTo(lampX - 4, lampY + 2);
          sctx.lineTo(lampX + 4, lampY + 2);
          sctx.lineTo(lampX + coneHalfSpread * 0.48, innerBottomY);
          sctx.lineTo(lampX - coneHalfSpread * 0.54, innerBottomY);
          sctx.closePath();
          sctx.fill();

          // Wooden utility pole & curved luminaire arm
          sctx.fillStyle = '#1b1714';
          sctx.beginPath();
          sctx.moveTo(poleBaseX - 5.5, poleBaseY);
          sctx.lineTo(poleBaseX + 5.5, poleBaseY);
          sctx.lineTo(poleBaseX + 3.2, poleTopY);
          sctx.lineTo(poleBaseX - 3.2, poleTopY);
          sctx.closePath();
          sctx.fill();

          // Warm amber rim light on the road-facing edge of the wooden pole
          sctx.strokeStyle =
            'rgba(251, 191, 36, ' + Math.min(0.56, 0.30 * glowPower).toFixed(3) + ')';
          sctx.lineWidth = 1.2;
          sctx.beginPath();
          sctx.moveTo(poleBaseX - 3.4, poleTopY + 14);
          sctx.lineTo(poleBaseX - 5.2, poleBaseY - 10);
          sctx.stroke();

          // Curved metal gooseneck luminaire arm
          sctx.strokeStyle = '#2b3242';
          sctx.lineWidth = 3;
          sctx.lineCap = 'round';
          sctx.beginPath();
          sctx.moveTo(poleBaseX - 2, poleTopY + 20);
          sctx.quadraticCurveTo(
            poleBaseX - armReach * 0.45,
            poleTopY - 4,
            lampX + 6,
            lampY - 3
          );
          sctx.stroke();

          // Lamp hood
          sctx.fillStyle = '#252c3b';
          sctx.beginPath();
          sctx.ellipse(lampX, lampY - 2, 14, 5, 0, Math.PI, Math.PI * 2);
          sctx.fill();

          // Glowing sodium-vapor bulb halo & core
          var flicker = prefersReducedMotion
            ? 1
            : 0.96 + 0.04 * Math.sin(t * 2.7 + Math.sin(t * 1.1));
          var bulbHaloR = (isNarrow ? 64 : 96) * glowPower * flicker;
          var bulbHalo = sctx.createRadialGradient(lampX, lampY + 2, 2, lampX, lampY + 2, bulbHaloR);
          bulbHalo.addColorStop(0, 'rgba(255, 251, 235, 0.96)');
          bulbHalo.addColorStop(0.14, 'rgba(251, 191, 36, ' + Math.min(0.76, 0.48 * glowPower).toFixed(3) + ')');
          bulbHalo.addColorStop(0.45, 'rgba(245, 158, 11, ' + Math.min(0.28, 0.17 * glowPower).toFixed(3) + ')');
          bulbHalo.addColorStop(1, 'rgba(245, 158, 11, 0)');
          sctx.fillStyle = bulbHalo;
          sctx.beginPath();
          sctx.arc(lampX, lampY + 2, bulbHaloR, 0, Math.PI * 2);
          sctx.fill();

          sctx.fillStyle = '#fffbeb';
          sctx.beginPath();
          sctx.ellipse(lampX, lampY + 1, 7.5, 4.2, 0, 0, Math.PI * 2);
          sctx.fill();

          // 9. Slow drifting golden fireflies & warm motes inside the cone & roadside grass (above the fold)
          var ffLimit = isNarrow ? 12 : fireflies.length;
          var ffTop = lampY + 22;
          var ffSpan = Math.max(140, coneBottomY - ffTop);
          for (var j = 0; j < ffLimit; j++) {
            var ff = fireflies[j];
            if (!prefersReducedMotion) {
              ff.x += (ff.vx + Math.sin(t * 0.7 + ff.phase) * 0.004) * dt;
              ff.y += (ff.vy + Math.cos(t * 0.6 + ff.phase) * 0.003) * dt;
              if (ff.y < 0.48) {
                ff.y = 0.96;
              }
              if (ff.x < 0.35) {
                ff.x = 0.94;
              } else if (ff.x > 0.96) {
                ff.x = 0.40;
              }
            }
            var fx = ff.inCone
              ? lampX + (ff.x - 0.68) * (isNarrow ? 210 : 360)
              : ff.x * cw;
            var fy = ffTop + ((ff.y - 0.48) / 0.48) * ffSpan;
            var fpulse = prefersReducedMotion
              ? 0.55
              : Math.max(0, 0.25 + 0.75 * Math.sin(t * ff.pulseSpeed + ff.phase));
            var fAlpha = fpulse * (ff.inCone ? 0.54 * glowPower : 0.44);
            if (fAlpha <= 0.04) {
              continue;
            }
            var fg = sctx.createRadialGradient(fx, fy, 0, fx, fy, ff.r * 3.8);
            fg.addColorStop(0, 'rgba(255, 244, 198, ' + Math.min(0.9, fAlpha).toFixed(3) + ')');
            fg.addColorStop(0.45, 'rgba(251, 191, 36, ' + (fAlpha * 0.45).toFixed(3) + ')');
            fg.addColorStop(1, 'rgba(251, 191, 36, 0)');
            sctx.fillStyle = fg;
            sctx.beginPath();
            sctx.arc(fx, fy, ff.r * 3.8, 0, Math.PI * 2);
            sctx.fill();
          }

          // Burst motes when Papa's switch is pulled
          for (var bm = burstMotes.length - 1; bm >= 0; bm--) {
            var mote = burstMotes[bm];
            mote.x += mote.vx * dt;
            mote.y += mote.vy * dt;
            mote.life -= dt * 0.85;
            if (mote.life <= 0) {
              burstMotes.splice(bm, 1);
              continue;
            }
            sctx.fillStyle = 'rgba(255, 236, 179, ' + (mote.life * 0.75).toFixed(3) + ')';
            sctx.beginPath();
            sctx.arc(mote.x, mote.y, mote.r, 0, Math.PI * 2);
            sctx.fill();
          }

          sctx.restore();
        }

        function tickSky(ts) {
          if (!lastTs) {
            lastTs = ts;
          }
          var dt = Math.min(0.05, Math.max(0.001, (ts - lastTs) * 0.001));
          lastTs = ts;

          if (prefersReducedMotion) {
            lightState.boost = lightState.targetBoost;
            lightState.surge = 0;
            lightState.dawn = lightState.targetDawn;
            lightState.px = 0;
            lightState.py = 0;
            syncSkySize();
            drawSkyFrame(0, 0.016);
            rafId = 0;
            return;
          }

          simTime += dt;

          var ease = 1 - Math.exp(-7 * dt);
          lightState.boost += (lightState.targetBoost - lightState.boost) * ease;
          lightState.surge *= Math.exp(-3.4 * dt);
          if (lightState.surge < 0.004) {
            lightState.surge = 0;
          }
          lightState.dawn += (lightState.targetDawn - lightState.dawn) * ease;
          lightState.px += (lightState.targetPx - lightState.px) * ease;
          lightState.py += (lightState.targetPy - lightState.py) * ease;

          syncSkySize();
          drawSkyFrame(simTime, dt);

          if (isVisible) {
            rafId = window.requestAnimationFrame(tickSky);
          } else {
            rafId = 0;
          }
        }

        requestSkyFrame = function () {
          if (!rafId && isVisible) {
            lastTs = 0;
            rafId = window.requestAnimationFrame(tickSky);
          }
        };

        // Allow clicking directly on the painted glowing streetlight in Act 0 even if the canvas has pointer-events: none
        var clickHost = section || skyCanvas;
        clickHost.addEventListener('click', function (ev) {
          if (
            ev.target &&
            ev.target.closest &&
            ev.target.closest('a, button, input, summary, details, [role="button"], #papa-lamp-hit, #papa-light-toggle')
          ) {
            return;
          }
          var rect = skyCanvas.getBoundingClientRect();
          var cx = ev.clientX - rect.left;
          var cy = ev.clientY - rect.top;
          if (
            Math.hypot(cx - lightState.lampScreenX, cy - lightState.lampScreenY) <=
            lightState.lampHitRadius
          ) {
            cycleStreetlight();
          }
        });

        if (window.ResizeObserver && section) {
          var ro = new ResizeObserver(function () {
            updateDawnTarget();
            requestSkyFrame();
          });
          ro.observe(section);
        }

        if (window.IntersectionObserver && section) {
          var io = new IntersectionObserver(
            function (entries) {
              isVisible = !!(entries[0] && entries[0].isIntersecting);
              if (isVisible) {
                requestSkyFrame();
              } else if (rafId) {
                window.cancelAnimationFrame(rafId);
                rafId = 0;
              }
            },
            { threshold: 0.01 }
          );
          io.observe(section);
        }

        window.addEventListener(
          'scroll',
          function () {
            updateDawnTarget();
            requestSkyFrame();
          },
          { passive: true }
        );

        window.addEventListener('resize', function () {
          updateDawnTarget();
          requestSkyFrame();
        });

        updateDawnTarget();
        syncSkySize();
        drawSkyFrame(0, 0.016);
        if (section) {
          section.setAttribute('data-sky-canvas', 'ready');
        }
        if (!prefersReducedMotion) {
          requestSkyFrame();
        }
      }
    }

    // Initialize state cleanly without triggering animation flash
    applyLightStep(0, false);
  }

  function initAll() {
    initNavDropdown();
    initPapaStreetlight();
    initTimelineSwitcher();
    initEvidenceClaims();
    initOmegaChapters();
    initSymphonyWorkflow();
    initSymphonyMap();
    initAtlasTurnPipeline();
    initCopyButtons();
    initInterestBanner();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initAll);
  } else {
    initAll();
  }
})();
