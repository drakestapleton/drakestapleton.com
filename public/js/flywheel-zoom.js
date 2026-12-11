(function () {
  'use strict';

  var MIN_ZOOM = 0.75;
  var MAX_ZOOM = 3.5;
  var WORLD_W = 1140;
  var WORLD_H = 540;

  var PALETTE = {
    bgBase: '#07090d',
    bgSurface: '#0c1017',
    bgCard: '#111722',
    bgElevated: '#161f2e',
    borderSubtle: '#1e293b',
    borderStrong: '#293548',
    inkPrimary: '#f1f5f9',
    inkSecondary: '#b0bed0',
    inkMuted: '#8e9fb8',
    cyan: '#38bdf8',
    cyanBright: '#22d3ee',
    phosphor: '#34d399',
    amber: '#f59e0b',
    indigo: '#818cf8'
  };

  var RUNGS = [
    {
      id: 0,
      tag: 'SYSTEM OVERVIEW · DGX SPARK GB10',
      statusText: '4-STAGE LOOP',
      statusClass: 'is-verified',
      title: '4-Stage Hardware & Software Feedback Loop',
      desc: 'Zoom in (0.75x to 3.50x) or select Rung 01-04 to inspect how verified test capsules, signed task routing, direct GPU tensor math, and an under-4 KiB compiler seed connect on real silicon.',
      metrics: [
        { label: 'CORPUS & PROOFS', val: '633 .omp · 23 thm' },
        { label: 'SILICON THROUGHPUT', val: '991.23 TFLOP/s' },
        { label: 'REFLEX & FAULT FLOOR', val: '5.5 us · XID=0' }
      ],
      cam: { zoom: 1.0, panX: 0, panY: 0 },
      accent: PALETTE.cyan
    },
    {
      id: 1,
      tag: 'RUNG 01 · VERIFIABLE-REWARD RSI',
      statusText: 'GEN-2 GB10 PASS · 7/7 W^X PARITY',
      statusClass: 'is-verified',
      title: 'Verified Proof & Training Loop (OMSC01 -> OLLMSP01/02)',
      desc: 'Live 48-SM GB10 VFIO closed-loop RSI (EXP-RSI-001 -> EXP-RSI-002) converged with 102 promotes, 12/12 streaming leak audits (collisions=0), strict Gen-2 improvement, and 7/7 GCP x86_64 Wormhole W^X parity.',
      metrics: [
        { label: 'GB10 RSI LOOP', val: '102 promotes · drift=0' },
        { label: 'NEGATIVE CONTROLS', val: '21 neg_ctrl · 17 fault' },
        { label: 'W^X PARITY SHA', val: '0x4c30641e · c0187942' }
      ],
      cam: { zoom: 2.15, panX: -325, panY: -120 },
      box: { x: -505, y: -215, w: 340, h: 162 },
      accent: PALETTE.cyan
    },
    {
      id: 2,
      tag: 'RUNG 02 · CAPSULE BOUNTY COLLIDER',
      statusText: '5-CONTINENT PASS · OMZG01 104b/128b',
      statusClass: 'is-verified',
      title: 'Trustless Capsule Bounty Collider (OMBN01 v2)',
      desc: 'All 7 GCP x86_64 regions + Pi 5 settled 16/16 Ed25519 receipts with 8/8 bit-exact Goldilocks OMZG01 FRI STARK fold (1-bit tamper -> rc=61, replay -> 409) and 2-region partition heal. MI300X silicon: NOT_RUN.',
      metrics: [
        { label: 'GLOBAL MESH', val: '7 GCP + Pi 5 · 16/16' },
        { label: 'TAMPER & REPLAY', val: 'rc=61 · HTTP 409' },
        { label: 'FRI STARK FOLD', val: '0xd34282ce · 8/8' }
      ],
      cam: { zoom: 2.15, panX: 325, panY: -120 },
      box: { x: 165, y: -215, w: 340, h: 162 },
      accent: PALETTE.phosphor
    },
    {
      id: 3,
      tag: 'RUNG 03 · CYBER-PHYSICAL REFLEX',
      statusText: '10K WIRE GB10 PASS · 0 UNSAFE DOORBELLS',
      statusClass: 'is-verified',
      title: 'Bare-Metal GPU & Reflex Control (OMAP01)',
      desc: 'Ingested 10,000 live authenticated OMTN01/OMBG01 frames across 5 continents + LAN into Spark 48-SM GB10 VFIO with inline Aegis INV-1..9: 9,506 doorbells, 494 hostile frames blocked, 5.5 us p50, 0 misses > 100 us.',
      metrics: [
        { label: 'LIVE WIRE FRAMES', val: '9,506 ok · 494 blocked' },
        { label: 'REFLEX LATENCY', val: '5.5 us p50 · 22.6 max' },
        { label: 'SAFETY & FAULTS', val: '0 unsafe · XID_DELTA=0' }
      ],
      cam: { zoom: 2.15, panX: 325, panY: 120 },
      box: { x: 165, y: 53, w: 340, h: 162 },
      accent: PALETTE.amber
    },
    {
      id: 4,
      tag: 'RUNG 04 · SEED CRYSTAL & SILICON',
      statusText: 'GATE-SIM & ECP5 PASS · 383 B COLD-BOOT',
      statusClass: 'is-verified',
      title: 'Seed-Crystal Boot & Silicon Co-Design (ORESSD01)',
      desc: '383 B ORESSD01 cold-boot (stage1 == stage2), Yosys 2,026-cell gate-level SAT + Verilator equivalence (illegal_grants=0), and open Lattice ECP5-85F bitstream (233.86 MHz). Physical FPGA USB flash & tape-out: NOT_RUN.',
      metrics: [
        { label: 'BOOTSTRAP SEED', val: '383 B · stage1==stage2' },
        { label: 'ECP5 BITSTREAM', val: '302,665 B · 233.86 MHz' },
        { label: 'GATE-LEVEL SAT', val: '7 faults caught · 0 leak' }
      ],
      cam: { zoom: 2.15, panX: -325, panY: 120 },
      box: { x: -505, y: 53, w: 340, h: 162 },
      accent: PALETTE.indigo
    }
  ];

  var DIE_BOX = { x: -136, y: -96, w: 272, h: 192 };

  function clamp(v, lo, hi) {
    return v < lo ? lo : v > hi ? hi : v;
  }

  function lerp(a, b, t) {
    return a + (b - a) * t;
  }

  function smoothstep(edge0, edge1, x) {
    var t = clamp((x - edge0) / (edge1 - edge0), 0, 1);
    return t * t * (3 - 2 * t);
  }

  function drawRoundedRect(ctx, x, y, w, h, r) {
    var rad = Math.min(r, w * 0.5, h * 0.5);
    ctx.beginPath();
    ctx.moveTo(x + rad, y);
    ctx.lineTo(x + w - rad, y);
    ctx.quadraticCurveTo(x + w, y, x + w, y + rad);
    ctx.lineTo(x + w, y + h - rad);
    ctx.quadraticCurveTo(x + w, y + h, x + w - rad, y + h);
    ctx.lineTo(x + rad, y + h);
    ctx.quadraticCurveTo(x, y + h, x, y + h - rad);
    ctx.lineTo(x, y + rad);
    ctx.quadraticCurveTo(x, y, x + rad, y);
    ctx.closePath();
  }

  function drawChamferRect(ctx, x, y, w, h, c) {
    ctx.beginPath();
    ctx.moveTo(x + c, y);
    ctx.lineTo(x + w - c, y);
    ctx.lineTo(x + w, y + c);
    ctx.lineTo(x + w, y + h - c);
    ctx.lineTo(x + w - c, y + h);
    ctx.lineTo(x + c, y + h);
    ctx.lineTo(x, y + h - c);
    ctx.lineTo(x, y + c);
    ctx.closePath();
  }

  function pointOnPolyline(pts, t) {
    var total = 0;
    var segs = [];
    for (var i = 0; i < pts.length - 1; i++) {
      var dx = pts[i + 1][0] - pts[i][0];
      var dy = pts[i + 1][1] - pts[i][1];
      var len = Math.hypot(dx, dy);
      segs.push(len);
      total += len;
    }
    var target = ((t % 1) + 1) % 1 * total;
    var acc = 0;
    for (var j = 0; j < segs.length; j++) {
      if (acc + segs[j] >= target || j === segs.length - 1) {
        var frac = segs[j] > 0 ? (target - acc) / segs[j] : 0;
        return [
          lerp(pts[j][0], pts[j + 1][0], frac),
          lerp(pts[j][1], pts[j + 1][1], frac)
        ];
      }
      acc += segs[j];
    }
    return pts[0];
  }

  function installToolbarKeyboardFallback(toolbar) {
    if (!toolbar || 'focusGroup' in HTMLElement.prototype) {
      return;
    }
    var items = Array.prototype.slice.call(
      toolbar.querySelectorAll('button:not([disabled])')
    );
    if (!items.length) {
      return;
    }
    items.forEach(function (b, idx) {
      b.tabIndex = idx === 0 ? 0 : -1;
    });
    toolbar.addEventListener('focusin', function (ev) {
      var target = ev.target;
      if (items.indexOf(target) !== -1) {
        items.forEach(function (b) {
          b.tabIndex = b === target ? 0 : -1;
        });
      }
    });
    toolbar.addEventListener('keydown', function (ev) {
      if (ev.isComposing) {
        return;
      }
      var currentIdx = items.indexOf(document.activeElement);
      if (currentIdx === -1) {
        return;
      }
      var rtl = getComputedStyle(toolbar).direction === 'rtl';
      var delta = 0;
      if (ev.key === 'ArrowRight') {
        delta = rtl ? -1 : 1;
      } else if (ev.key === 'ArrowLeft') {
        delta = rtl ? 1 : -1;
      } else if (ev.key === 'Home') {
        ev.preventDefault();
        items[0].focus();
        return;
      } else if (ev.key === 'End') {
        ev.preventDefault();
        items[items.length - 1].focus();
        return;
      }
      if (delta !== 0) {
        ev.preventDefault();
        var nextIdx = (currentIdx + delta + items.length) % items.length;
        items[nextIdx].focus();
      }
    });
  }

  function initFlywheelStage() {
    var stage = document.getElementById('flywheel-stage');
    var canvas = document.getElementById('fwz-canvas');
    var viewport = document.getElementById('fwz-viewport');
    if (!stage || !canvas || !viewport) {
      return;
    }
    var ctx = canvas.getContext('2d');
    if (!ctx) {
      return;
    }

    var toolbar = stage.querySelector('[role="toolbar"]');
    installToolbarKeyboardFallback(toolbar);

    var zoomReadout = document.getElementById('fwz-zoom-readout');
    var lodBadge = document.getElementById('fwz-lod-badge');
    var coordsReadout = document.getElementById('fwz-coords-readout');
    var hudTag = document.getElementById('fwz-hud-tag');
    var hudStatus = document.getElementById('fwz-hud-status');
    var hudTitle = document.getElementById('fwz-hud-title');
    var hudDesc = document.getElementById('fwz-hud-desc');
    var hudM1Label = document.getElementById('fwz-hud-m1-label');
    var hudM1Val = document.getElementById('fwz-hud-m1-val');
    var hudM2Label = document.getElementById('fwz-hud-m2-label');
    var hudM2Val = document.getElementById('fwz-hud-m2-val');
    var hudM3Label = document.getElementById('fwz-hud-m3-label');
    var hudM3Val = document.getElementById('fwz-hud-m3-val');
    var statusLive = document.getElementById('fwz-status-live');
    var motionBtn = stage.querySelector('[data-fwz-action="motion-toggle"]');
    var rungButtons = Array.prototype.slice.call(
      stage.querySelectorAll('[data-fwz-rung]')
    );
    var flywheelCards = Array.prototype.slice.call(
      document.querySelectorAll('[data-flywheel-card]')
    );

    var prefersReducedMotion =
      window.matchMedia &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    var state = {
      zoom: 1.0,
      targetZoom: 1.0,
      panX: 0,
      panY: 0,
      targetPanX: 0,
      targetPanY: 0,
      activeRung: 0,
      hoverRung: -1,
      liveMotion: !prefersReducedMotion,
      simTime: 0,
      lastTs: 0,
      dragging: false,
      dragMoved: false,
      dragStartX: 0,
      dragStartY: 0,
      dragOriginPanX: 0,
      dragOriginPanY: 0,
      cssWidth: 1120,
      cssHeight: 540,
      dpr: 1,
      rafId: 0
    };

    if (motionBtn) {
      motionBtn.setAttribute('aria-pressed', state.liveMotion ? 'true' : 'false');
      motionBtn.textContent = state.liveMotion ? 'Live Bus' : 'Paused Bus';
    }

    function baseScale() {
      return Math.min(state.cssWidth / WORLD_W, state.cssHeight / WORLD_H);
    }

    function clampPan(px, py, z) {
      var maxX = 460;
      var maxY = 230;
      if (z < 0.9) {
        maxX = 240;
        maxY = 120;
      }
      return {
        x: clamp(px, -maxX, maxX),
        y: clamp(py, -maxY, maxY)
      };
    }

    function screenToWorld(clientX, clientY) {
      var rect = canvas.getBoundingClientRect();
      var sx = clientX - rect.left;
      var sy = clientY - rect.top;
      var s = baseScale() * state.zoom;
      var wx = (sx - rect.width * 0.5) / s + state.panX;
      var wy = (sy - rect.height * 0.5) / s + state.panY;
      return { x: wx, y: wy };
    }

    function syncCanvasSize() {
      var rect = viewport.getBoundingClientRect();
      var w = Math.max(300, Math.round(rect.width));
      var h = w < 640 ? 400 : Math.min(560, Math.max(440, Math.round(w * 0.485)));
      var dpr = Math.min(window.devicePixelRatio || 1, 2.5);
      state.cssWidth = w;
      state.cssHeight = h;
      state.dpr = dpr;
      canvas.style.height = h + 'px';
      if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
        canvas.width = Math.round(w * dpr);
        canvas.height = Math.round(h * dpr);
      }
    }

    function announce(msg) {
      if (statusLive) {
        statusLive.textContent = msg;
      }
    }

    function updateReadouts() {
      if (zoomReadout) {
        zoomReadout.textContent = state.zoom.toFixed(2) + 'x';
      }
      if (lodBadge) {
        if (state.zoom < 1.25) {
          lodBadge.textContent = 'L1 · BENCH TOPOLOGY';
        } else if (state.zoom < 2.15) {
          lodBadge.textContent = 'L2 · DIE & SIGNAL BUS';
        } else {
          lodBadge.textContent = 'L3 · REGISTER MICRO';
        }
      }
      if (coordsReadout) {
        coordsReadout.textContent =
          'X:' + Math.round(state.panX) +
          ' Y:' + Math.round(state.panY) +
          ' · GB10 SM121';
      }
    }

    function focusRung(rungId, shouldAnnounce) {
      var id = clamp(rungId, 0, 4);
      var info = RUNGS[id];
      state.activeRung = id;
      state.targetZoom = info.cam.zoom;
      state.targetPanX = info.cam.panX;
      state.targetPanY = info.cam.panY;

      rungButtons.forEach(function (btn) {
        var btnId = parseInt(btn.getAttribute('data-fwz-rung') || '0', 10);
        btn.setAttribute('aria-pressed', btnId === id ? 'true' : 'false');
      });

      flywheelCards.forEach(function (card) {
        var cId = parseInt(card.getAttribute('data-flywheel-card') || '0', 10);
        card.classList.toggle('is-focused', id !== 0 && cId === id);
      });

      if (hudTag) {
        hudTag.textContent = info.tag;
        hudTag.style.color = info.accent;
      }
      if (hudStatus) {
        hudStatus.textContent = info.statusText;
        hudStatus.className = 'fwz-hud-status ' + info.statusClass;
      }
      if (hudTitle) {
        hudTitle.textContent = info.title;
      }
      if (hudDesc) {
        hudDesc.textContent = info.desc;
      }
      if (hudM1Label && hudM1Val) {
        hudM1Label.textContent = info.metrics[0].label;
        hudM1Val.textContent = info.metrics[0].val;
      }
      if (hudM2Label && hudM2Val) {
        hudM2Label.textContent = info.metrics[1].label;
        hudM2Val.textContent = info.metrics[1].val;
      }
      if (hudM3Label && hudM3Val) {
        hudM3Label.textContent = info.metrics[2].label;
        hudM3Val.textContent = info.metrics[2].val;
      }

      if (shouldAnnounce) {
        announce('Focused ' + info.tag + ' at ' + info.cam.zoom.toFixed(2) + 'x zoom.');
      }
      scheduleFrame();
    }

    function zoomBy(factor, anchorClientX, anchorClientY) {
      var prevTargetZ = state.targetZoom;
      var nextZ = clamp(prevTargetZ * factor, MIN_ZOOM, MAX_ZOOM);
      if (Math.abs(nextZ - prevTargetZ) < 0.001) {
        return;
      }
      if (typeof anchorClientX === 'number' && typeof anchorClientY === 'number') {
        var rect = canvas.getBoundingClientRect();
        var sx = anchorClientX - rect.left - rect.width * 0.5;
        var sy = anchorClientY - rect.top - rect.height * 0.5;
        var bs = baseScale();
        var wx = sx / (bs * prevTargetZ) + state.targetPanX;
        var wy = sy / (bs * prevTargetZ) + state.targetPanY;
        var nextPanX = wx - sx / (bs * nextZ);
        var nextPanY = wy - sy / (bs * nextZ);
        var clamped = clampPan(nextPanX, nextPanY, nextZ);
        state.targetPanX = clamped.x;
        state.targetPanY = clamped.y;
      }
      state.targetZoom = nextZ;
      scheduleFrame();
    }

    // Draw background PCB substrate and engineering coordinate grid
    function drawBenchSubstrate(ctx, lod2, lod3) {
      // Matte obsidian PCB bench floor
      ctx.fillStyle = PALETTE.bgBase;
      ctx.fillRect(-760, -420, 1520, 840);

      // Subtle concentric radial instrument glow under GB10 die
      var grad = ctx.createRadialGradient(0, 0, 24, 0, 0, 440);
      grad.addColorStop(0, 'rgba(56, 189, 248, 0.10)');
      grad.addColorStop(0.45, 'rgba(52, 211, 153, 0.04)');
      grad.addColorStop(1, 'rgba(7, 9, 13, 0)');
      ctx.fillStyle = grad;
      ctx.fillRect(-620, -340, 1240, 680);

      // Coarse bench grid (40px)
      ctx.strokeStyle = 'rgba(30, 41, 59, 0.46)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (var gx = -640; gx <= 640; gx += 40) {
        ctx.moveTo(gx, -320);
        ctx.lineTo(gx, 320);
      }
      for (var gy = -320; gy <= 320; gy += 40) {
        ctx.moveTo(-640, gy);
        ctx.lineTo(640, gy);
      }
      ctx.stroke();

      // Fine wafer sub-grid when zoomed in (LOD2+)
      if (lod2 > 0.02) {
        ctx.strokeStyle = 'rgba(56, 189, 248, ' + (0.09 * lod2).toFixed(3) + ')';
        ctx.lineWidth = 0.6;
        ctx.beginPath();
        for (var fx = -560; fx <= 560; fx += 10) {
          ctx.moveTo(fx, -280);
          ctx.lineTo(fx, 280);
        }
        for (var fy = -280; fy <= 280; fy += 10) {
          ctx.moveTo(-560, fy);
          ctx.lineTo(560, fy);
        }
        ctx.stroke();
      }

      // Outer instrument bench chassis frame & corner registration fiducials
      ctx.strokeStyle = PALETTE.borderStrong;
      ctx.lineWidth = 1.4;
      drawChamferRect(ctx, -545, -245, 1090, 490, 18);
      ctx.stroke();

      // Power rails & peripheral PCIe/C2C pin strips visible on zoom out/overview
      ctx.fillStyle = PALETTE.bgSurface;
      for (var p = -480; p <= 480; p += 24) {
        ctx.fillRect(p - 4, -252, 8, 5);
        ctx.fillRect(p - 4, 247, 8, 5);
      }

      // Micro fiducial coordinates at deep zoom
      if (lod3 > 0.05) {
        ctx.fillStyle = 'rgba(142, 159, 184, ' + (0.55 * lod3).toFixed(3) + ')';
        ctx.font = '600 6px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.textAlign = 'left';
        ctx.fillText('BENCH_REV: SM121_GB10_C2C', -532, -230);
        ctx.fillText('V_CORE: 0.785V · TEMP: 48.2C · XID: 0', 340, -230);
      }
    }

    // Draw closed-loop signal buses and radial die links with animated pulses
    function drawSignalBuses(ctx, t, lod2) {
      var loopPaths = [
        {
          pts: [[-165, -134], [0, -172], [165, -134]],
          color: PALETTE.cyan,
          label: 'VERIFIED .OMP + NEG_CTRL -> K_6 MESH',
          speed: 0.28,
          phase: 0.0
        },
        {
          pts: [[335, -53], [395, 0], [335, 53]],
          color: PALETTE.phosphor,
          label: 'OMTN01 -> OMEGA-DRV',
          speed: 0.31,
          phase: 0.25
        },
        {
          pts: [[165, 134], [0, 172], [-165, 134]],
          color: PALETTE.amber,
          label: 'INV-1..9 + QMD HAZARDS -> CHIPS.TSV',
          speed: 0.28,
          phase: 0.5
        },
        {
          pts: [[-335, 53], [-395, 0], [-335, -53]],
          color: PALETTE.indigo,
          label: 'SEED + CONTROLS -> NEXT EPOCH',
          speed: 0.31,
          phase: 0.75
        }
      ];

      // Radial GB10 die-to-rung C2C / MMIO buses
      var radialBuses = [
        { pts: [[-136, -64], [-185, -88]], color: PALETTE.cyan, phase: 0.1 },
        { pts: [[136, -64], [185, -88]], color: PALETTE.phosphor, phase: 0.35 },
        { pts: [[136, 64], [185, 88]], color: PALETTE.amber, phase: 0.6 },
        { pts: [[-136, 64], [-185, 88]], color: PALETTE.indigo, phase: 0.85 }
      ];

      // Draw outer closed-loop tracks
      loopPaths.forEach(function (bus) {
        ctx.save();
        ctx.strokeStyle = 'rgba(41, 53, 72, 0.85)';
        ctx.lineWidth = 6;
        ctx.lineCap = 'round';
        ctx.lineJoin = 'round';
        ctx.beginPath();
        ctx.moveTo(bus.pts[0][0], bus.pts[0][1]);
        for (var i = 1; i < bus.pts.length; i++) {
          ctx.lineTo(bus.pts[i][0], bus.pts[i][1]);
        }
        ctx.stroke();

        ctx.strokeStyle = bus.color;
        ctx.globalAlpha = 0.65;
        ctx.lineWidth = 1.6;
        ctx.setLineDash([6, 5]);
        ctx.lineDashOffset = -t * 28;
        ctx.stroke();
        ctx.setLineDash([]);

        // Animated dual telemetry packets along the bus
        for (var k = 0; k < 2; k++) {
          var pos = pointOnPolyline(bus.pts, t * bus.speed + bus.phase + k * 0.5);
          ctx.globalAlpha = 0.25;
          ctx.fillStyle = bus.color;
          ctx.beginPath();
          ctx.arc(pos[0], pos[1], 7, 0, Math.PI * 2);
          ctx.fill();

          ctx.globalAlpha = 1;
          ctx.beginPath();
          ctx.arc(pos[0], pos[1], 3, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.restore();
      });

      // Bus labels
      ctx.save();
      ctx.font = '700 8.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'center';
      ctx.fillStyle = PALETTE.cyan;
      ctx.fillText('VERIFIED .OMP + KILLED NEG_CTRL_* -> K_6 BOUNTY MESH', 0, -184);
      ctx.fillStyle = PALETTE.amber;
      ctx.fillText('INV-1..9 + QMD SCOREBOARD -> ORESSD01 CO-DESIGN', 0, 192);
      ctx.restore();

      // Draw radial C2C / DMA buses to center die
      radialBuses.forEach(function (rb) {
        ctx.save();
        ctx.strokeStyle = rb.color;
        ctx.globalAlpha = 0.45 + 0.3 * lod2;
        ctx.lineWidth = 1.8;
        ctx.beginPath();
        ctx.moveTo(rb.pts[0][0], rb.pts[0][1]);
        ctx.lineTo(rb.pts[1][0], rb.pts[1][1]);
        ctx.stroke();

        var pt = pointOnPolyline(rb.pts, t * 0.55 + rb.phase);
        ctx.globalAlpha = 1;
        ctx.fillStyle = rb.color;
        ctx.beginPath();
        ctx.arc(pt[0], pt[1], 2.8, 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      });
    }

    // Draw the central Blackwell SM121 / DGX Spark GB10 Silicon Die
    function drawCenterDie(ctx, t, lod2, lod3) {
      var x = DIE_BOX.x;
      var y = DIE_BOX.y;
      var w = DIE_BOX.w;
      var h = DIE_BOX.h;

      // Outer obsidian substrate with gold/cyan package pins
      ctx.fillStyle = PALETTE.bgSurface;
      ctx.strokeStyle = PALETTE.cyan;
      ctx.lineWidth = 1.6;
      drawChamferRect(ctx, x, y, w, h, 14);
      ctx.fill();
      ctx.stroke();

      // Perimeter wirebond pins along top & bottom edges
      ctx.fillStyle = 'rgba(56, 189, 248, 0.55)';
      for (var px = x + 22; px <= x + w - 26; px += 12) {
        ctx.fillRect(px, y - 4, 5, 4);
        ctx.fillRect(px, y + h, 5, 4);
      }
      ctx.fillStyle = 'rgba(52, 211, 153, 0.55)';
      for (var py = y + 22; py <= y + h - 26; py += 12) {
        ctx.fillRect(x - 4, py, 4, 5);
        ctx.fillRect(x + w, py, 4, 5);
      }

      // Header inside die
      ctx.fillStyle = PALETTE.cyan;
      ctx.font = '700 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'center';
      ctx.fillText('DGX SPARK GB10 · BLACKWELL SM121', 0, y + 19);

      // 4x3 SM121 Tensor Core Tile Grid inside die
      var gridX = x + 20;
      var gridY = y + 29;
      var cols = 4;
      var rows = 3;
      var gap = 6;
      var tileW = (w - 40 - (cols - 1) * gap) / cols;
      var tileH = (h - 76 - (rows - 1) * gap) / rows;

      for (var r = 0; r < rows; r++) {
        for (var c = 0; c < cols; c++) {
          var tx = gridX + c * (tileW + gap);
          var ty = gridY + r * (tileH + gap);
          var pulse = 0.5 + 0.5 * Math.sin(t * 2.4 + r * 0.9 + c * 1.1);
          ctx.fillStyle = PALETTE.bgCard;
          ctx.strokeStyle =
            pulse > 0.72
              ? 'rgba(52, 211, 153, 0.75)'
              : 'rgba(56, 189, 248, 0.35)';
          ctx.lineWidth = 1;
          drawRoundedRect(ctx, tx, ty, tileW, tileH, 3);
          ctx.fill();
          ctx.stroke();

          // Micro-zoom LOD3: Warp lanes inside each SM121 tile
          if (lod3 > 0.05) {
            ctx.fillStyle = 'rgba(56, 189, 248, ' + (0.45 * lod3 * pulse).toFixed(3) + ')';
            var subH = (tileH - 8) / 4;
            for (var s = 0; s < 4; s++) {
              ctx.fillRect(tx + 4, ty + 4 + s * subH, (tileW - 8) * (0.45 + 0.5 * pulse), Math.max(1.5, subH - 2));
            }
            ctx.fillStyle = 'rgba(241, 245, 249, ' + (0.75 * lod3).toFixed(3) + ')';
            ctx.font = '600 5px ui-monospace, SFMono-Regular, Menlo, monospace';
            ctx.textAlign = 'left';
            ctx.fillText('SM' + (r * cols + c), tx + 4, ty + 9);
          } else if (lod2 > 0.1) {
            ctx.fillStyle = 'rgba(176, 190, 208, ' + (0.55 * lod2).toFixed(3) + ')';
            ctx.font = '600 6.5px ui-monospace, SFMono-Regular, Menlo, monospace';
            ctx.textAlign = 'center';
            ctx.fillText('TC-' + (r * cols + c), tx + tileW * 0.5, ty + tileH * 0.58);
          }
        }
      }

      // Live Die Telemetry Bar at bottom of center package
      ctx.fillStyle = PALETTE.bgBase;
      ctx.strokeStyle = PALETTE.borderSubtle;
      ctx.lineWidth = 1;
      drawRoundedRect(ctx, x + 16, y + h - 38, w - 32, 24, 4);
      ctx.fill();
      ctx.stroke();

      ctx.fillStyle = PALETTE.phosphor;
      ctx.font = '700 9px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'center';
      ctx.fillText('991.23 TF OMMA · 941.17 TF NVFP4 · 10 us RING', 0, y + h - 22);
    }

    // Draw each of the 4 Rung Instrument Bays with LOD1/LOD2/LOD3 detail
    function drawRungBay(ctx, rung, t, lod2, lod3) {
      var b = rung.box;
      var isSelected = state.activeRung === rung.id;
      var isHovered = state.hoverRung === rung.id;

      ctx.save();
      if (isSelected || isHovered) {
        ctx.shadowColor = rung.accent;
        ctx.shadowBlur = isSelected ? 18 : 10;
      }

      ctx.fillStyle = isSelected ? PALETTE.bgElevated : PALETTE.bgCard;
      ctx.strokeStyle = rung.accent;
      ctx.lineWidth = isSelected ? 2.2 : 1.4;
      drawRoundedRect(ctx, b.x, b.y, b.w, b.h, 8);
      ctx.fill();
      ctx.stroke();
      ctx.shadowBlur = 0;

      // Top accent bar
      ctx.fillStyle = rung.accent;
      ctx.fillRect(b.x + 12, b.y + 1, b.w - 24, 2);

      // Status LED dot
      var ledPulse = 0.65 + 0.35 * Math.sin(t * 3 + rung.id);
      ctx.fillStyle = rung.id === 3 ? PALETTE.amber : PALETTE.phosphor;
      ctx.globalAlpha = ledPulse;
      ctx.beginPath();
      ctx.arc(b.x + b.w - 18, b.y + 20, 4, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;

      // Tag & Headline
      ctx.fillStyle = rung.accent;
      ctx.font = '700 10px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'left';
      ctx.fillText(rung.tag, b.x + 16, b.y + 23);

      ctx.fillStyle = PALETTE.inkPrimary;
      ctx.font = '700 14px Inter, ui-sans-serif, system-ui, sans-serif';
      var shortTitles = {
        1: 'Verifiable-Reward RSI Loop',
        2: 'Trustless Capsule Bounty Collider',
        3: 'Cyber-Physical Reflex Appliance',
        4: 'Seed-Crystal Silicon Co-Design'
      };
      ctx.fillText(shortTitles[rung.id], b.x + 16, b.y + 44);

      // Sub-module compartment box (always crisp, expands visually with LOD2/LOD3)
      var subX = b.x + 14;
      var subY = b.y + 56;
      var subW = b.w - 28;
      var subH = b.h - 70;
      ctx.fillStyle = PALETTE.bgBase;
      ctx.strokeStyle = PALETTE.borderSubtle;
      ctx.lineWidth = 1;
      drawRoundedRect(ctx, subX, subY, subW, subH, 5);
      ctx.fill();
      ctx.stroke();

      // Render rung-specific internal hardware / verification micro-circuitry
      if (rung.id === 1) {
        drawRung1Detail(ctx, subX, subY, subW, subH, t, lod2, lod3);
      } else if (rung.id === 2) {
        drawRung2Detail(ctx, subX, subY, subW, subH, t, lod2, lod3);
      } else if (rung.id === 3) {
        drawRung3Detail(ctx, subX, subY, subW, subH, t, lod2, lod3);
      } else if (rung.id === 4) {
        drawRung4Detail(ctx, subX, subY, subW, subH, t, lod2, lod3);
      }

      ctx.restore();
    }

    function drawRung1Detail(ctx, x, y, w, h, t, lod2, lod3) {
      ctx.fillStyle = PALETTE.inkSecondary;
      ctx.font = '600 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'left';
      ctx.fillText('633 .omp · 576/576 Owl · 23 Lean thm', x + 10, y + 18);

      // Three sub-stage blocks: Capsule -> E=0/E>0 Gate -> OLLMSP01/02
      var bw = (w - 36) / 3;
      var bh = h - 38;
      var by = y + 28;
      var labels = ['672B .OMP', 'E=0 / E>0', 'HELIX AI'];
      var subs = ['Goldilocks', '21 neg_ctrl', '17 adv_fault'];
      for (var i = 0; i < 3; i++) {
        var bx = x + 10 + i * (bw + 8);
        ctx.fillStyle = PALETTE.bgCard;
        ctx.strokeStyle = i === 1 ? PALETTE.phosphor : PALETTE.cyan;
        ctx.lineWidth = 0.9;
        drawRoundedRect(ctx, bx, by, bw, bh, 3);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = PALETTE.inkPrimary;
        ctx.font = '700 8px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(labels[i], bx + 6, by + 15);
        ctx.fillStyle = PALETTE.inkMuted;
        ctx.font = '500 7.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(subs[i], bx + 6, by + 28);

        if (lod3 > 0.05) {
          ctx.fillStyle = 'rgba(56, 189, 248, ' + (0.75 * lod3).toFixed(3) + ')';
          ctx.font = '600 5.5px ui-monospace, SFMono-Regular, Menlo, monospace';
          var regText =
            i === 0
              ? 'p=2^64-2^32+1'
              : i === 1
                ? 'SHA256: E=0 OK'
                : 'RLVR EPOCH +1';
          ctx.fillText(regText, bx + 6, by + bh - 8);
        }
      }
      if (lod2 > 0.1) {
        var pulseX = x + 10 + ((t * 44) % (w - 24));
        ctx.fillStyle = 'rgba(56, 189, 248, ' + (0.7 * lod2).toFixed(3) + ')';
        ctx.fillRect(pulseX, by + bh - 3, 14, 2);
      }
    }

    function drawRung2Detail(ctx, x, y, w, h, t, lod2, lod3) {
      ctx.fillStyle = PALETTE.inkSecondary;
      ctx.font = '600 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'left';
      ctx.fillText('K_6 Mesh · OMTN01 · rc=61 · replay->409', x + 10, y + 18);

      // Draw miniature K_6 complete 6-node graph on left + Queue A/B/C on right
      var cx = x + 64;
      var cy = y + 58;
      var rad = 26;
      var nodes = [];
      for (var i = 0; i < 6; i++) {
        var ang = (i * Math.PI * 2) / 6 - Math.PI / 2;
        nodes.push([cx + Math.cos(ang) * rad, cy + Math.sin(ang) * rad]);
      }

      ctx.strokeStyle = 'rgba(52, 211, 153, 0.35)';
      ctx.lineWidth = 0.8;
      ctx.beginPath();
      for (var a = 0; a < 6; a++) {
        for (var b = a + 1; b < 6; b++) {
          ctx.moveTo(nodes[a][0], nodes[a][1]);
          ctx.lineTo(nodes[b][0], nodes[b][1]);
        }
      }
      ctx.stroke();

      for (var n = 0; n < 6; n++) {
        var active = Math.floor(t * 3) % 6 === n;
        ctx.fillStyle = active ? PALETTE.cyanBright : PALETTE.phosphor;
        ctx.beginPath();
        ctx.arc(nodes[n][0], nodes[n][1], active ? 3.8 : 2.8, 0, Math.PI * 2);
        ctx.fill();
      }

      // Queue slots on right
      var qx = x + 124;
      var qw = w - 134;
      var queues = [
        'Q-A: 4D SU(3) [1.1215, 15]',
        'Q-B: LABS / Erdos / CA',
        'Q-C: SM121 / Xe3 / RV64'
      ];
      for (var q = 0; q < 3; q++) {
        var qy = y + 27 + q * 21;
        ctx.fillStyle = PALETTE.bgCard;
        ctx.strokeStyle = PALETTE.borderStrong;
        drawRoundedRect(ctx, qx, qy, qw, 17, 3);
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = PALETTE.inkPrimary;
        ctx.font = '600 7.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(queues[q], qx + 7, qy + 11.5);
      }

      if (lod3 > 0.05) {
        ctx.fillStyle = 'rgba(52, 211, 153, ' + (0.8 * lod3).toFixed(3) + ')';
        ctx.font = '600 5.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText('ED25519: 1-BIT TAMPER -> RC=61', x + 10, y + h - 5);
      }
    }

    function drawRung3Detail(ctx, x, y, w, h, t, lod2, lod3) {
      ctx.fillStyle = PALETTE.inkSecondary;
      ctx.font = '600 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'left';
      ctx.fillText('5.8 us p50 Reflex · INV-1..9 · 0 miss >100us', x + 10, y + 18);

      // Real-time procedural oscilloscope trace inside Rung 3
      var sx = x + 10;
      var sy = y + 28;
      var sw = w - 20;
      var sh = h - 38;
      ctx.fillStyle = PALETTE.bgCard;
      ctx.strokeStyle = PALETTE.borderStrong;
      drawRoundedRect(ctx, sx, sy, sw, sh, 4);
      ctx.fill();
      ctx.stroke();

      // Oscilloscope center line
      ctx.strokeStyle = 'rgba(245, 158, 11, 0.22)';
      ctx.lineWidth = 0.8;
      ctx.beginPath();
      ctx.moveTo(sx + 6, sy + sh * 0.52);
      ctx.lineTo(sx + sw - 6, sy + sh * 0.52);
      ctx.stroke();

      // Reflex pulse waveform
      ctx.strokeStyle = PALETTE.amber;
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      var steps = 48;
      for (var i = 0; i <= steps; i++) {
        var fx = sx + 8 + (i / steps) * (sw - 16);
        var phase = (i / steps) * 10 - t * 3.5;
        var amp = Math.sin(phase) * 7 + Math.sin(phase * 2.7) * 4;
        var fy = sy + sh * 0.52 - amp;
        if (i === 0) {
          ctx.moveTo(fx, fy);
        } else {
          ctx.lineTo(fx, fy);
        }
      }
      ctx.stroke();

      if (lod2 > 0.1) {
        ctx.fillStyle = 'rgba(241, 245, 249, ' + (0.85 * lod2).toFixed(3) + ')';
        ctx.font = '700 7.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText('OMDRV_QEMU.EFI · OMEGA-BLACKBOX', sx + 8, sy + 12);
      }
      if (lod3 > 0.05) {
        ctx.fillStyle = 'rgba(245, 158, 11, ' + (0.85 * lod3).toFixed(3) + ')';
        ctx.font = '600 5.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText('MMIO BAR0[0x0040]: RING_HEAD=0x04F2 XID=0', sx + 8, sy + sh - 5);
      }
    }

    function drawRung4Detail(ctx, x, y, w, h, t, lod2, lod3) {
      ctx.fillStyle = PALETTE.inkSecondary;
      ctx.font = '600 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'left';
      ctx.fillText('< 4 KiB Seed · stage1==stage2 · chips.tsv', x + 10, y + 18);

      // Left: Seed Crystal Lattice | Right: Declarative Hardware Registers
      var lx = x + 10;
      var ly = y + 28;
      var lw = 96;
      var lh = h - 38;
      ctx.fillStyle = PALETTE.bgCard;
      ctx.strokeStyle = PALETTE.indigo;
      drawRoundedRect(ctx, lx, ly, lw, lh, 4);
      ctx.fill();
      ctx.stroke();

      // Crystal diamond lattice
      var cx = lx + lw * 0.5;
      var cy = ly + lh * 0.5;
      ctx.strokeStyle = PALETTE.cyanBright;
      ctx.lineWidth = 1.1;
      ctx.beginPath();
      ctx.moveTo(cx, cy - 18);
      ctx.lineTo(cx + 22, cy);
      ctx.lineTo(cx, cy + 18);
      ctx.lineTo(cx - 22, cy);
      ctx.closePath();
      ctx.stroke();
      ctx.fillStyle = 'rgba(129, 140, 248, 0.25)';
      ctx.fill();

      ctx.fillStyle = PALETTE.inkPrimary;
      ctx.font = '700 7.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'center';
      ctx.fillText('ORESSD01', cx, cy + 3);
      ctx.textAlign = 'left';

      var rx = lx + lw + 10;
      var rw = w - lw - 30;
      var rows = [
        'STAGE1 == STAGE2 HASH OK',
        'CHIPS.TSV + QMD INV-9 GATE',
        'NEG_CTRL TORUS SEAM GUARD'
      ];
      for (var r = 0; r < 3; r++) {
        var ry = ly + r * 20;
        ctx.fillStyle = PALETTE.bgCard;
        ctx.strokeStyle = PALETTE.borderStrong;
        drawRoundedRect(ctx, rx, ry, rw, 16, 3);
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = r === 2 ? PALETTE.phosphor : PALETTE.inkPrimary;
        ctx.font = '600 7.2px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(rows[r], rx + 7, ry + 11);
      }

      if (lod3 > 0.05) {
        ctx.fillStyle = 'rgba(129, 140, 248, ' + (0.85 * lod3).toFixed(3) + ')';
        ctx.font = '600 5.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText('QMD_INV9_SCOREBOARD: LOCKED', rx, ly + lh - 1);
      }
      if (lod2 > 0.1) {
        var scanY = ly + 4 + ((t * 16) % (lh - 8));
        ctx.fillStyle = 'rgba(129, 140, 248, ' + (0.45 * lod2).toFixed(3) + ')';
        ctx.fillRect(lx + 4, scanY, lw - 8, 1.5);
      }
    }

    function renderFrame(ts) {
      if (!state.lastTs) {
        state.lastTs = ts;
      }
      var dt = Math.min(0.05, (ts - state.lastTs) * 0.001);
      state.lastTs = ts;

      if (state.liveMotion) {
        state.simTime += dt;
      }

      // Critically damped camera easing
      var ease = 1 - Math.exp(-12 * dt);
      state.zoom = lerp(state.zoom, state.targetZoom, ease);
      state.panX = lerp(state.panX, state.targetPanX, ease);
      state.panY = lerp(state.panY, state.targetPanY, ease);

      if (Math.abs(state.zoom - state.targetZoom) < 0.0008) {
        state.zoom = state.targetZoom;
      }
      if (Math.abs(state.panX - state.targetPanX) < 0.1) {
        state.panX = state.targetPanX;
      }
      if (Math.abs(state.panY - state.targetPanY) < 0.1) {
        state.panY = state.targetPanY;
      }

      syncCanvasSize();
      updateReadouts();

      ctx.save();
      ctx.setTransform(state.dpr, 0, 0, state.dpr, 0, 0);
      ctx.clearRect(0, 0, state.cssWidth, state.cssHeight);

      var scale = baseScale() * state.zoom;
      ctx.translate(state.cssWidth * 0.5, state.cssHeight * 0.5);
      ctx.scale(scale, scale);
      ctx.translate(-state.panX, -state.panY);

      var lod2 = smoothstep(1.15, 1.85, state.zoom);
      var lod3 = smoothstep(2.05, 2.85, state.zoom);

      drawBenchSubstrate(ctx, lod2, lod3);
      drawSignalBuses(ctx, state.simTime, lod2);
      drawCenterDie(ctx, state.simTime, lod2, lod3);

      for (var i = 1; i <= 4; i++) {
        drawRungBay(ctx, RUNGS[i], state.simTime, lod2, lod3);
      }

      ctx.restore();

      var settling =
        Math.abs(state.zoom - state.targetZoom) > 0.0008 ||
        Math.abs(state.panX - state.targetPanX) > 0.1 ||
        Math.abs(state.panY - state.targetPanY) > 0.1;

      if (state.liveMotion || settling) {
        state.rafId = window.requestAnimationFrame(renderFrame);
      } else {
        state.rafId = 0;
      }
    }

    function scheduleFrame() {
      if (!state.rafId) {
        state.lastTs = 0;
        state.rafId = window.requestAnimationFrame(renderFrame);
      }
    }

    function hitTestRung(worldX, worldY) {
      for (var i = 1; i <= 4; i++) {
        var b = RUNGS[i].box;
        if (
          worldX >= b.x &&
          worldX <= b.x + b.w &&
          worldY >= b.y &&
          worldY <= b.y + b.h
        ) {
          return i;
        }
      }
      return -1;
    }

    // Toolbar button clicks
    stage.addEventListener('click', function (ev) {
      var btn = ev.target.closest('button');
      if (!btn || !stage.contains(btn)) {
        return;
      }
      var action = btn.getAttribute('data-fwz-action');
      var rungAttr = btn.getAttribute('data-fwz-rung');

      if (action === 'zoom-in') {
        zoomBy(1.28);
        announce('Zoomed in to ' + state.targetZoom.toFixed(2) + 'x.');
      } else if (action === 'zoom-out') {
        zoomBy(1 / 1.28);
        announce('Zoomed out to ' + state.targetZoom.toFixed(2) + 'x.');
      } else if (action === 'reset') {
        focusRung(0, true);
      } else if (action === 'motion-toggle') {
        state.liveMotion = !state.liveMotion;
        btn.setAttribute('aria-pressed', state.liveMotion ? 'true' : 'false');
        btn.textContent = state.liveMotion ? 'Live Bus' : 'Paused Bus';
        announce(state.liveMotion ? 'Live signal bus animation enabled.' : 'Signal bus animation paused.');
        scheduleFrame();
      } else if (rungAttr !== null) {
        focusRung(parseInt(rungAttr, 10), true);
      }
    });

    // Wheel zoom on canvas
    canvas.addEventListener(
      'wheel',
      function (ev) {
        ev.preventDefault();
        var factor = ev.deltaY < 0 ? 1.14 : 1 / 1.14;
        zoomBy(factor, ev.clientX, ev.clientY);
      },
      { passive: false }
    );

    // Pointer drag-to-pan and click-to-focus rung
    canvas.addEventListener('pointerdown', function (ev) {
      if (ev.button !== 0) {
        return;
      }
      state.dragging = true;
      state.dragMoved = false;
      state.dragStartX = ev.clientX;
      state.dragStartY = ev.clientY;
      state.dragOriginPanX = state.targetPanX;
      state.dragOriginPanY = state.targetPanY;
      canvas.classList.add('is-dragging');
      if (canvas.setPointerCapture) {
        try {
          canvas.setPointerCapture(ev.pointerId);
        } catch (_) {}
      }
    });

    canvas.addEventListener('pointermove', function (ev) {
      if (state.dragging) {
        var dx = ev.clientX - state.dragStartX;
        var dy = ev.clientY - state.dragStartY;
        if (Math.hypot(dx, dy) > 4) {
          state.dragMoved = true;
        }
        var s = baseScale() * state.targetZoom;
        var clamped = clampPan(
          state.dragOriginPanX - dx / s,
          state.dragOriginPanY - dy / s,
          state.targetZoom
        );
        state.targetPanX = clamped.x;
        state.targetPanY = clamped.y;
        scheduleFrame();
      } else {
        var w = screenToWorld(ev.clientX, ev.clientY);
        var hit = hitTestRung(w.x, w.y);
        if (hit !== state.hoverRung) {
          state.hoverRung = hit;
          canvas.style.cursor = hit !== -1 ? 'pointer' : 'grab';
          scheduleFrame();
        }
      }
    });

    function endDrag(ev) {
      if (!state.dragging) {
        return;
      }
      state.dragging = false;
      canvas.classList.remove('is-dragging');
      if (canvas.releasePointerCapture && ev && typeof ev.pointerId === 'number') {
        try {
          if (!canvas.hasPointerCapture || canvas.hasPointerCapture(ev.pointerId)) {
            canvas.releasePointerCapture(ev.pointerId);
          }
        } catch (_) {}
      }
      if (!state.dragMoved) {
        var w = screenToWorld(ev.clientX, ev.clientY);
        var hit = hitTestRung(w.x, w.y);
        if (hit !== -1) {
          focusRung(hit, true);
        } else if (
          w.x >= DIE_BOX.x &&
          w.x <= DIE_BOX.x + DIE_BOX.w &&
          w.y >= DIE_BOX.y &&
          w.y <= DIE_BOX.y + DIE_BOX.h
        ) {
          state.targetZoom = 2.45;
          state.targetPanX = 0;
          state.targetPanY = 0;
          announce('Focused Blackwell SM121 / DGX Spark GB10 core die.');
          scheduleFrame();
        }
      }
    }

    canvas.addEventListener('pointerup', endDrag);
    canvas.addEventListener('pointercancel', endDrag);
    canvas.addEventListener('pointerleave', function () {
      if (state.hoverRung !== -1) {
        state.hoverRung = -1;
        canvas.style.cursor = 'grab';
        scheduleFrame();
      }
    });

    // Keyboard controls when viewport is focused
    viewport.addEventListener('keydown', function (ev) {
      if (ev.isComposing) {
        return;
      }
      var panStep = 55 / state.targetZoom;
      if (ev.key === '+' || ev.key === '=') {
        ev.preventDefault();
        zoomBy(1.24);
      } else if (ev.key === '-' || ev.key === '_') {
        ev.preventDefault();
        zoomBy(1 / 1.24);
      } else if (ev.key === '0') {
        ev.preventDefault();
        focusRung(0, true);
      } else if (ev.key === '1' || ev.key === '2' || ev.key === '3' || ev.key === '4') {
        ev.preventDefault();
        focusRung(parseInt(ev.key, 10), true);
      } else if (ev.key === 'ArrowLeft') {
        ev.preventDefault();
        state.targetPanX = clampPan(state.targetPanX - panStep, state.targetPanY, state.targetZoom).x;
        scheduleFrame();
      } else if (ev.key === 'ArrowRight') {
        ev.preventDefault();
        state.targetPanX = clampPan(state.targetPanX + panStep, state.targetPanY, state.targetZoom).x;
        scheduleFrame();
      } else if (ev.key === 'ArrowUp') {
        ev.preventDefault();
        state.targetPanY = clampPan(state.targetPanX, state.targetPanY - panStep, state.targetZoom).y;
        scheduleFrame();
      } else if (ev.key === 'ArrowDown') {
        ev.preventDefault();
        state.targetPanY = clampPan(state.targetPanX, state.targetPanY + panStep, state.targetZoom).y;
        scheduleFrame();
      }
    });

    // Card click synchronization below stage
    flywheelCards.forEach(function (card) {
      card.addEventListener('click', function () {
        var cId = parseInt(card.getAttribute('data-flywheel-card') || '0', 10);
        if (cId >= 1 && cId <= 4) {
          focusRung(cId, true);
        }
      });
    });

    window.addEventListener('resize', function () {
      scheduleFrame();
    });

    focusRung(0, false);
    scheduleFrame();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initFlywheelStage);
  } else {
    initFlywheelStage();
  }
})();
