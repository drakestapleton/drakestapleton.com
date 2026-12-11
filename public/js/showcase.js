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

  function initAll() {
    initNavDropdown();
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
