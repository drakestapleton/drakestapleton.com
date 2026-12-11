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
        : 'Papa paid out of his own pocket to put a streetlight on Red Tuttle Rd so his grandsons would be safe walking in the dark. Real care does not make speeches about safety. It turns a light on so you can see the road yourself.';

    var reflections = [
      defaultNote,
      'I have been poking the box since I was a farm kid on Red Tuttle Rd. Tell me not to touch a switch and the first thing I want to know is what is wired behind the plate, why it hums, and whether it fails safe when somebody pulls it twice.',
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
                  : 'Back to Red Tuttle Rd';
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
      var isNativeButton = lampHit.tagName === 'BUTTON';
      if (!isNativeButton) {
        if (!lampHit.hasAttribute('role')) {
          lampHit.setAttribute('role', 'button');
        }
        if (!lampHit.hasAttribute('tabindex')) {
          lampHit.setAttribute('tabindex', '0');
        }
        lampHit.addEventListener('keydown', function (ev) {
          if (ev.key === 'Enter' || ev.key === ' ') {
            ev.preventDefault();
            cycleStreetlight();
          }
        });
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

    // Transparent living atmospheric overlay layered cleanly over /images/red-tuttle-rd.jpg (1344x756)
    var spawnBurstMotes = null;
    var requestSkyFrame = null;

    if (skyCanvas && skyCanvas.getContext) {
      var sctx = skyCanvas.getContext('2d');
      if (sctx) {
        var IMG_W = 1344;
        var IMG_H = 756;
        var MOON_U = 0.681;
        var MOON_V = 0.172;
        var LAMP_U = 0.736;
        var LAMP_V = 0.362;
        var POOL_U = 0.692;
        var POOL_V = 0.768;

        var photoEl = section ? section.querySelector('.red-tuttle-photo') : null;
        var cw = 1280;
        var ch = 760;
        var dpr = 1;
        var rafId = 0;
        var isVisible = true;
        var simTime = 0;
        var lastTs = 0;

        // Deterministic PRNG for serene star glints & fireflies
        var seed = 19930516;
        function rand() {
          seed = (seed * 1664525 + 1013904223) >>> 0;
          return seed / 4294967296;
        }

        var starColors = [
          [255, 250, 238], // lunar cream
          [222, 236, 255], // pale blue-white
          [253, 224, 166], // warm starlight amber
          [248, 220, 206]  // soft rose-gold
        ];

        // Twinkling sky glints in normalized artwork coordinates (upper sky above treeline, clear of Moon disc)
        var skyGlints = [];
        for (var si = 0; si < 56; si++) {
          var su = 0.03 + rand() * 0.94;
          var sv = 0.03 + rand() * 0.42;
          // Skip right over the full Moon disc so stars never glint on top of the Moon
          if (Math.hypot((su - MOON_U) * 1.77, sv - MOON_V) < 0.075) {
            sv = 0.04 + rand() * 0.16;
            su = 0.05 + rand() * 0.48;
          }
          var isHero = si < 10;
          skyGlints.push({
            u: su,
            v: sv,
            r: isHero ? 1.35 + rand() * 0.85 : 0.65 + rand() * 0.75,
            baseAlpha: isHero ? 0.62 + rand() * 0.25 : 0.25 + rand() * 0.38,
            speed: 0.55 + rand() * 1.15,
            phase: rand() * Math.PI * 2,
            color: starColors[Math.floor(rand() * starColors.length)],
            hero: isHero
          });
        }

        // Slow golden fireflies & warm motes drifting around Papa's streetlight cone, fence & Tennessee grass
        var fireflies = [];
        for (var fi = 0; fi < 18; fi++) {
          var inCone = fi < 8;
          fireflies.push({
            u: inCone ? LAMP_U - 0.09 + rand() * 0.16 : 0.44 + rand() * 0.48,
            v: inCone ? LAMP_V + 0.06 + rand() * 0.40 : 0.54 + rand() * 0.36,
            vu: (rand() - 0.5) * 0.006,
            vv: -0.0025 - rand() * 0.0045,
            r: 1.15 + rand() * 1.45,
            phase: rand() * Math.PI * 2,
            pulseSpeed: 0.85 + rand() * 1.25,
            inCone: inCone
          });
        }

        var burstMotes = [];
        spawnBurstMotes = function () {
          if (prefersReducedMotion) {
            return;
          }
          for (var bi = 0; bi < 8; bi++) {
            var angle = Math.PI * 0.2 + rand() * Math.PI * 0.6;
            burstMotes.push({
              x: lightState.lampScreenX + (rand() - 0.5) * 20,
              y: lightState.lampScreenY + 6 + rand() * 24,
              vx: Math.cos(angle) * (10 + rand() * 22) * (rand() > 0.5 ? 1 : -1),
              vy: 14 + rand() * 28,
              life: 1.0,
              r: 1.2 + rand() * 1.6
            });
          }
        };

        var meteor = {
          active: false,
          cooldown: 5.5,
          u: 0,
          v: 0,
          vu: 0,
          vv: 0,
          life: 0,
          maxLife: 1.1
        };

        function readObjectPosition(isNarrow) {
          var fallbackX = isNarrow ? 0.72 : 0.68;
          var fallbackY = isNarrow ? 0.35 : 0.5;
          if (!photoEl || !window.getComputedStyle) {
            return { x: fallbackX, y: fallbackY };
          }
          var raw = window.getComputedStyle(photoEl).objectPosition || '';
          var parts = raw.trim().split(/\s+/);
          if (parts.length < 2) {
            return { x: fallbackX, y: fallbackY };
          }
          function parsePos(token, fb) {
            if (token === 'left' || token === 'top') {
              return 0;
            }
            if (token === 'center') {
              return 0.5;
            }
            if (token === 'right' || token === 'bottom') {
              return 1;
            }
            if (token.slice(-1) === '%') {
              var pct = parseFloat(token);
              if (!isNaN(pct)) {
                return pct / 100;
              }
            }
            return fb;
          }
          return {
            x: parsePos(parts[0], fallbackX),
            y: parsePos(parts[1], fallbackY)
          };
        }

        function computeCoverTransform() {
          var isNarrow = cw < 720;
          var pos = readObjectPosition(isNarrow);
          var scale = Math.max(cw / IMG_W, ch / IMG_H);
          var drawnW = IMG_W * scale;
          var drawnH = IMG_H * scale;
          var offsetX = (cw - drawnW) * pos.x;
          var offsetY = (ch - drawnH) * pos.y;
          return {
            isNarrow: isNarrow,
            scale: scale,
            drawnW: drawnW,
            drawnH: drawnH,
            offsetX: offsetX,
            offsetY: offsetY
          };
        }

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

        function syncLampHotspot(lampX, lampY) {
          if (!lampHit || lampHit.tagName !== 'BUTTON') {
            return;
          }
          if (lampX > 0 && lampX < cw && lampY > 0 && lampY < ch) {
            lampHit.style.left = lampX.toFixed(1) + 'px';
            lampHit.style.right = 'auto';
            lampHit.style.top = lampY.toFixed(1) + 'px';
            lampHit.style.bottom = 'auto';
            lampHit.style.transform = 'translate(-50%, -50%)';
          }
        }

        function drawSkyFrame(t, dt) {
          var map = computeCoverTransform();
          var isNarrow = map.isNarrow;
          var boost = lightState.boost;
          var surge = lightState.surge;
          var dawn = lightState.dawn;
          var glowPower = 1 + boost * 0.65 + surge * 0.85;

          function toScreen(u, v) {
            return {
              x: map.offsetX + u * map.drawnW,
              y: map.offsetY + v * map.drawnH
            };
          }

          var moonPt = toScreen(MOON_U, MOON_V);
          var lampPt = toScreen(LAMP_U, LAMP_V);
          var poolPt = toScreen(POOL_U, POOL_V);

          lightState.lampScreenX = lampPt.x;
          lightState.lampScreenY = lampPt.y;
          lightState.lampHitRadius = isNarrow ? 58 : 76;
          syncLampHotspot(lampPt.x, lampPt.y);

          sctx.save();
          sctx.setTransform(dpr, 0, 0, dpr, 0, 0);
          // Fully transparent overlay so /images/red-tuttle-rd.jpg shines through untouched
          sctx.clearRect(0, 0, cw, ch);

          // 1. Subtle scroll-driven dawn warmth rising along the lower horizon
          if (dawn > 0.01) {
            sctx.save();
            sctx.globalCompositeOperation = 'screen';
            var dawnGrad = sctx.createLinearGradient(0, ch * 0.52, 0, ch);
            dawnGrad.addColorStop(0, 'rgba(234, 138, 76, 0)');
            dawnGrad.addColorStop(0.62, 'rgba(206, 118, 62, ' + (0.12 * dawn).toFixed(3) + ')');
            dawnGrad.addColorStop(1, 'rgba(246, 198, 126, ' + (0.20 * dawn).toFixed(3) + ')');
            sctx.fillStyle = dawnGrad;
            sctx.fillRect(0, ch * 0.5, cw, ch * 0.5);
            sctx.restore();
          }

          // 2. Delicate twinkling star glints in the upper sky
          var glintLimit = isNarrow ? 34 : skyGlints.length;
          for (var i = 0; i < glintLimit; i++) {
            var st = skyGlints[i];
            var pt = toScreen(st.u, st.v);
            if (pt.x < -10 || pt.x > cw + 10 || pt.y < -10 || pt.y > ch + 10) {
              continue;
            }
            var tw = prefersReducedMotion
              ? 0.45
              : Math.pow(0.5 + 0.5 * Math.sin(t * st.speed + st.phase), 2);
            var alpha = st.baseAlpha * tw * (1 - dawn * 0.4);
            if (alpha <= 0.03) {
              continue;
            }
            var c = st.color;
            sctx.fillStyle =
              'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + alpha.toFixed(3) + ')';
            sctx.beginPath();
            sctx.arc(pt.x, pt.y, st.r, 0, Math.PI * 2);
            sctx.fill();

            if (st.hero && alpha > 0.35) {
              var arm = st.r * (2.8 + tw * 2.2);
              sctx.strokeStyle =
                'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + (alpha * 0.55).toFixed(3) + ')';
              sctx.lineWidth = 0.75;
              sctx.beginPath();
              sctx.moveTo(pt.x - arm, pt.y);
              sctx.lineTo(pt.x + arm, pt.y);
              sctx.moveTo(pt.x, pt.y - arm);
              sctx.lineTo(pt.x, pt.y + arm);
              sctx.stroke();
            }
          }

          // 3. Rare slow, graceful shooting star across the upper night sky
          if (!prefersReducedMotion) {
            if (!meteor.active) {
              meteor.cooldown -= dt;
              if (meteor.cooldown <= 0) {
                meteor.active = true;
                meteor.life = 0;
                meteor.maxLife = 1.05 + Math.random() * 0.45;
                meteor.u = 0.32 + Math.random() * 0.44;
                meteor.v = 0.05 + Math.random() * 0.16;
                meteor.vu = (0.14 + Math.random() * 0.08) * (Math.random() > 0.3 ? -1 : 1);
                meteor.vv = 0.06 + Math.random() * 0.05;
                meteor.cooldown = 8.5 + Math.random() * 6.5;
              }
            } else {
              meteor.life += dt;
              var mp = meteor.life / meteor.maxLife;
              if (mp >= 1) {
                meteor.active = false;
              } else {
                var head = toScreen(
                  meteor.u + meteor.vu * meteor.life,
                  meteor.v + meteor.vv * meteor.life
                );
                var tail = toScreen(
                  meteor.u + meteor.vu * Math.max(0, meteor.life - 0.16),
                  meteor.v + meteor.vv * Math.max(0, meteor.life - 0.16)
                );
                var fade = Math.sin(mp * Math.PI);
                var mGrad = sctx.createLinearGradient(head.x, head.y, tail.x, tail.y);
                mGrad.addColorStop(0, 'rgba(255, 251, 240, ' + (0.85 * fade).toFixed(3) + ')');
                mGrad.addColorStop(0.38, 'rgba(251, 211, 141, ' + (0.42 * fade).toFixed(3) + ')');
                mGrad.addColorStop(1, 'rgba(251, 211, 141, 0)');
                sctx.strokeStyle = mGrad;
                sctx.lineWidth = 1.4;
                sctx.lineCap = 'round';
                sctx.beginPath();
                sctx.moveTo(head.x, head.y);
                sctx.lineTo(tail.x, tail.y);
                sctx.stroke();
              }
            }
          }

          // 4. Soft breathing pearlescent aura around the real full Moon in the artwork
          sctx.save();
          sctx.globalCompositeOperation = 'screen';
          var moonBreath = prefersReducedMotion ? 1 : 1 + 0.045 * Math.sin(t * 0.65);
          var moonAuraR = 135 * map.scale * moonBreath;
          var moonAura = sctx.createRadialGradient(
            moonPt.x,
            moonPt.y,
            24 * map.scale,
            moonPt.x,
            moonPt.y,
            moonAuraR
          );
          moonAura.addColorStop(0, 'rgba(255, 248, 232, 0.14)');
          moonAura.addColorStop(0.35, 'rgba(232, 224, 206, 0.065)');
          moonAura.addColorStop(1, 'rgba(180, 196, 224, 0)');
          sctx.fillStyle = moonAura;
          sctx.beginPath();
          sctx.arc(moonPt.x, moonPt.y, moonAuraR, 0, Math.PI * 2);
          sctx.fill();

          // 5. Papa's sodium-vapor streetlight living halo, volumetric cone & warm asphalt bloom
          var flicker = prefersReducedMotion
            ? 1
            : 0.96 + 0.04 * Math.sin(t * 2.4 + Math.sin(t * 1.15));
          var bulbR = (isNarrow ? 88 : 112) * map.scale * (0.95 + boost * 0.28 + surge * 0.35) * flicker;
          var bulbGrad = sctx.createRadialGradient(
            lampPt.x,
            lampPt.y,
            2,
            lampPt.x,
            lampPt.y,
            bulbR
          );
          bulbGrad.addColorStop(
            0,
            'rgba(255, 249, 226, ' + Math.min(0.72, 0.28 * glowPower).toFixed(3) + ')'
          );
          bulbGrad.addColorStop(
            0.22,
            'rgba(251, 191, 36, ' + Math.min(0.52, 0.20 * glowPower).toFixed(3) + ')'
          );
          bulbGrad.addColorStop(
            0.58,
            'rgba(245, 158, 11, ' + Math.min(0.24, 0.095 * glowPower).toFixed(3) + ')'
          );
          bulbGrad.addColorStop(1, 'rgba(245, 158, 11, 0)');
          sctx.fillStyle = bulbGrad;
          sctx.beginPath();
          sctx.arc(lampPt.x, lampPt.y, bulbR, 0, Math.PI * 2);
          sctx.fill();

          // Volumetric sodium-amber cone spilling down from Papa's real bulb onto Red Tuttle Rd
          var coneBottomY = poolPt.y + 72 * map.scale;
          var coneSpreadL = 175 * map.scale * (1 + boost * 0.14 + surge * 0.1);
          var coneSpreadR = 135 * map.scale * (1 + boost * 0.14 + surge * 0.1);
          var coneAlphaBase = (0.11 + boost * 0.14 + surge * 0.16) * flicker;
          var coneGrad = sctx.createLinearGradient(lampPt.x, lampPt.y, poolPt.x, coneBottomY);
          coneGrad.addColorStop(0, 'rgba(255, 232, 162, ' + Math.min(0.45, coneAlphaBase * 1.45).toFixed(3) + ')');
          coneGrad.addColorStop(0.38, 'rgba(245, 176, 65, ' + Math.min(0.28, coneAlphaBase * 0.85).toFixed(3) + ')');
          coneGrad.addColorStop(0.78, 'rgba(217, 119, 6, ' + Math.min(0.14, coneAlphaBase * 0.38).toFixed(3) + ')');
          coneGrad.addColorStop(1, 'rgba(217, 119, 6, 0)');
          sctx.fillStyle = coneGrad;
          sctx.beginPath();
          sctx.moveTo(lampPt.x - 8 * map.scale, lampPt.y + 2);
          sctx.lineTo(lampPt.x + 8 * map.scale, lampPt.y + 2);
          sctx.lineTo(poolPt.x + coneSpreadR, coneBottomY);
          sctx.lineTo(poolPt.x - coneSpreadL, coneBottomY);
          sctx.closePath();
          sctx.fill();

          // Extra warm amber shimmer on the asphalt pool when boosted / pulsed
          if (boost > 0.02 || surge > 0.02) {
            var poolRx = 185 * map.scale * (1 + boost * 0.12);
            var poolRy = 42 * map.scale;
            var poolAlpha = Math.min(0.32, (boost * 0.14 + surge * 0.2) * flicker);
            var poolGrad = sctx.createRadialGradient(poolPt.x, poolPt.y, 4, poolPt.x, poolPt.y, poolRx);
            poolGrad.addColorStop(0, 'rgba(255, 214, 130, ' + poolAlpha.toFixed(3) + ')');
            poolGrad.addColorStop(0.5, 'rgba(245, 158, 11, ' + (poolAlpha * 0.45).toFixed(3) + ')');
            poolGrad.addColorStop(1, 'rgba(245, 158, 11, 0)');
            sctx.save();
            sctx.translate(poolPt.x, poolPt.y);
            sctx.scale(1, poolRy / poolRx);
            sctx.fillStyle = poolGrad;
            sctx.beginPath();
            sctx.arc(0, 0, poolRx, 0, Math.PI * 2);
            sctx.fill();
            sctx.restore();
          }

          // 6. Slow golden fireflies & warm motes drifting through Papa's light cone & Tennessee grass
          var ffLimit = isNarrow ? 11 : fireflies.length;
          for (var j = 0; j < ffLimit; j++) {
            var ff = fireflies[j];
            if (!prefersReducedMotion) {
              ff.u += (ff.vu + Math.sin(t * 0.65 + ff.phase) * 0.0025) * dt;
              ff.v += (ff.vv + Math.cos(t * 0.55 + ff.phase) * 0.002) * dt;
              if (ff.v < (ff.inCone ? LAMP_V + 0.02 : 0.48)) {
                ff.v = 0.88;
              }
              if (ff.u < 0.40) {
                ff.u = 0.90;
              } else if (ff.u > 0.94) {
                ff.u = 0.46;
              }
            }
            var fp = toScreen(ff.u, ff.v);
            if (fp.x < -12 || fp.x > cw + 12 || fp.y < -12 || fp.y > ch + 12) {
              continue;
            }
            var fpulse = prefersReducedMotion
              ? 0.48
              : Math.max(0, 0.2 + 0.8 * Math.sin(t * ff.pulseSpeed + ff.phase));
            var fAlpha = fpulse * (ff.inCone ? 0.50 * Math.min(1.5, glowPower) : 0.42);
            if (fAlpha <= 0.04) {
              continue;
            }
            var fr = ff.r * 3.8;
            var fg = sctx.createRadialGradient(fp.x, fp.y, 0, fp.x, fp.y, fr);
            fg.addColorStop(0, 'rgba(255, 245, 202, ' + Math.min(0.92, fAlpha).toFixed(3) + ')');
            fg.addColorStop(0.42, 'rgba(251, 191, 36, ' + (fAlpha * 0.45).toFixed(3) + ')');
            fg.addColorStop(1, 'rgba(251, 191, 36, 0)');
            sctx.fillStyle = fg;
            sctx.beginPath();
            sctx.arc(fp.x, fp.y, fr, 0, Math.PI * 2);
            sctx.fill();
          }

          // Burst golden motes released when Papa's switch or streetlight is clicked
          for (var bm = burstMotes.length - 1; bm >= 0; bm--) {
            var mote = burstMotes[bm];
            mote.x += mote.vx * dt;
            mote.y += mote.vy * dt;
            mote.life -= dt * 0.82;
            if (mote.life <= 0) {
              burstMotes.splice(bm, 1);
              continue;
            }
            var mg = sctx.createRadialGradient(mote.x, mote.y, 0, mote.x, mote.y, mote.r * 3.5);
            mg.addColorStop(0, 'rgba(255, 246, 208, ' + (mote.life * 0.88).toFixed(3) + ')');
            mg.addColorStop(0.5, 'rgba(251, 191, 36, ' + (mote.life * 0.4).toFixed(3) + ')');
            mg.addColorStop(1, 'rgba(251, 191, 36, 0)');
            sctx.fillStyle = mg;
            sctx.beginPath();
            sctx.arc(mote.x, mote.y, mote.r * 3.5, 0, Math.PI * 2);
            sctx.fill();
          }

          sctx.restore();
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

  function initLibraryStats() {
    var nodes = document.querySelectorAll('[data-lib-stat]');
    if (!nodes.length || typeof window.fetch !== 'function') {
      return;
    }

    function fmtInt(v) {
      var n = Number(v);
      return Number.isFinite(n) ? n.toLocaleString('en-US') : null;
    }

    window
      .fetch('/library-stats.json', { cache: 'no-store' })
      .then(function (r) {
        return r.ok ? r.json() : null;
      })
      .then(function (d) {
        if (!d || typeof d !== 'object') {
          return;
        }
        var dois = fmtInt(d.live_zenodo_dois);
        var total = fmtInt(d.total_library_papers || d.live_zenodo_dois);
        var latest = fmtInt(d.latest_paper_number);
        var theorems = fmtInt(d.lean_theorems);
        var controls = fmtInt(d.broken_model_controls);
        var vnodes = fmtInt(d.verification_nodes);

        nodes.forEach(function (el) {
          var key = el.getAttribute('data-lib-stat');
          if (key === 'dois-number' && dois) {
            el.textContent = dois;
          } else if (key === 'dois-through' && dois && latest) {
            el.textContent = dois + ' DOIs (through Paper #' + latest + ')';
          } else if (key === 'dois-ratio' && dois && total && latest) {
            el.textContent = dois + '/' + total + ' Owl Library (through Paper #' + latest + ')';
          } else if (key === 'latest-paper' && latest) {
            el.textContent = 'Paper #' + latest;
          } else if (key === 'theorems-plus' && theorems) {
            el.textContent = theorems + '+ Lean 4 theorems';
          } else if (key === 'theorems-pill' && theorems) {
            el.textContent = theorems + '+ Lean 4 Theorems · 0 sorry';
          } else if (key === 'controls-plus' && controls) {
            el.textContent = controls + '+ broken-model checks';
          } else if (key === 'nodes-count' && vnodes) {
            el.textContent = vnodes + ' verification nodes';
          } else if (key === 'updated-utc' && typeof d.updated_utc === 'string' && d.updated_utc) {
            el.textContent = d.updated_utc;
          }
        });
      })
      .catch(function () {});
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
    initLibraryStats();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initAll);
  } else {
    initAll();
  }
})();
