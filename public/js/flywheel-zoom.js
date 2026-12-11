(function () {
  'use strict';

  var DESKTOP_WORLD_W = 1140;
  var DESKTOP_WORLD_H = 540;
  var MOBILE_WORLD_W = 392;
  var MOBILE_WORLD_H = 760;

  var PALETTE = {
    bgBase: '#0a0d14',
    bgSurface: '#111622',
    bgCard: '#171d2c',
    bgElevated: '#1f283d',
    borderSubtle: '#2a3449',
    borderStrong: '#3f4e6b',
    inkPrimary: '#f6f0e4',
    inkSecondary: '#d5cbb8',
    inkMuted: '#a69c8a',
    cyan: '#5cc8f8',
    cyanBright: '#7dd3fc',
    phosphor: '#4ade9c',
    amber: '#f5b041',
    amberWarm: '#fbbf24',
    indigo: '#a5a6f6'
  };

  var RUNGS = [
    {
      id: 0,
      tag: 'SYSTEM OVERVIEW · DGX SPARK GB10',
      statusText: '4-STAGE LOOP',
      statusClass: 'is-verified',
      title: '4-Stage Hardware & Software Feedback Loop',
      desc: 'Click or tap any stage (Rung 01-04) or the center Blackwell chip to zoom in. Click or tap again anywhere to zoom smoothly back out.',
      metrics: [
        { label: 'CORPUS & PROOFS', val: '633 .omp · 23 thm' },
        { label: 'SILICON THROUGHPUT', val: '991.23 TFLOP/s' },
        { label: 'REFLEX & FAULT FLOOR', val: '5.5 us · XID=0' }
      ],
      accent: PALETTE.amber
    },
    {
      id: 1,
      tag: 'RUNG 01 · VERIFIABLE-REWARD RSI',
      statusText: 'GEN-2 GB10 PASS · 7/7 W^X PARITY',
      statusClass: 'is-verified',
      title: 'Verified Proof & Training Loop (OMSC01 -> OLLMSP01/02)',
      shortTitle: 'Verifiable-Reward RSI Loop',
      subSummary: '633 .omp · 102 promotes · 21 neg_ctrl',
      mobileFocusSummary: '102 promotes · drift=0 · 7/7 W^X',
      desc: 'Live 48-SM GB10 VFIO closed-loop RSI (EXP-RSI-001 -> EXP-RSI-002) converged with 102 promotes, 12/12 streaming leak audits (collisions=0), strict Gen-2 improvement, and 7/7 GCP x86_64 Wormhole W^X parity.',
      metrics: [
        { label: 'GB10 RSI LOOP', val: '102 promotes · drift=0' },
        { label: 'NEGATIVE CONTROLS', val: '21 neg_ctrl · 17 fault' },
        { label: 'W^X PARITY SHA', val: '0x4c30641e · c0187942' }
      ],
      desktopCam: { zoom: 2.1, panX: -325, panY: -120 },
      desktopBox: { x: -505, y: -215, w: 340, h: 162 },
      mobileCam: { zoom: 1.05, panX: 0, panY: -82 },
      mobileBox: { x: -174, y: -290, w: 348, h: 112 },
      accent: PALETTE.cyan
    },
    {
      id: 2,
      tag: 'RUNG 02 · CAPSULE BOUNTY COLLIDER',
      statusText: '5-CONTINENT PASS · OMZG01 104b/128b',
      statusClass: 'is-verified',
      title: 'Trustless Capsule Bounty Collider (OMBN01 v2)',
      shortTitle: 'Capsule Bounty Collider',
      subSummary: '7 GCP + Pi 5 · 16/16 receipts · rc=61',
      mobileFocusSummary: '7 GCP + Pi 5 · 16/16 · rc=61 / 409',
      desc: 'All 7 GCP x86_64 regions + Pi 5 settled 16/16 Ed25519 receipts with 8/8 bit-exact Goldilocks OMZG01 FRI STARK fold (1-bit tamper -> rc=61, replay -> 409) and 2-region partition heal. MI300X silicon: NOT_RUN.',
      metrics: [
        { label: 'GLOBAL MESH', val: '7 GCP + Pi 5 · 16/16' },
        { label: 'TAMPER & REPLAY', val: 'rc=61 · HTTP 409' },
        { label: 'FRI STARK FOLD', val: '0xd34282ce · 8/8' }
      ],
      desktopCam: { zoom: 2.1, panX: 325, panY: -120 },
      desktopBox: { x: 165, y: -215, w: 340, h: 162 },
      mobileCam: { zoom: 1.05, panX: 0, panY: -40 },
      mobileBox: { x: -174, y: -162, w: 348, h: 112 },
      accent: PALETTE.phosphor
    },
    {
      id: 3,
      tag: 'RUNG 03 · CYBER-PHYSICAL REFLEX',
      statusText: '10K WIRE GB10 PASS · 0 UNSAFE DOORBELLS',
      statusClass: 'is-verified',
      title: 'Bare-Metal GPU & Reflex Control (OMAP01)',
      shortTitle: 'Cyber-Physical Reflex Appliance',
      subSummary: '5.5 us p50 · 9,506 doorbells · XID=0',
      mobileFocusSummary: '9,506 ok · 494 blocked · XID=0',
      desc: 'Ingested 10,000 live authenticated OMTN01/OMBG01 frames across 5 continents + LAN into Spark 48-SM GB10 VFIO with inline Aegis INV-1..9: 9,506 doorbells, 494 hostile frames blocked, 5.5 us p50, 0 misses > 100 us.',
      metrics: [
        { label: 'LIVE WIRE FRAMES', val: '9,506 ok · 494 blocked' },
        { label: 'REFLEX LATENCY', val: '5.5 us p50 · 22.6 max' },
        { label: 'SAFETY & FAULTS', val: '0 unsafe · XID_DELTA=0' }
      ],
      desktopCam: { zoom: 2.1, panX: 325, panY: 120 },
      desktopBox: { x: 165, y: 53, w: 340, h: 162 },
      mobileCam: { zoom: 1.05, panX: 0, panY: 56 },
      mobileBox: { x: -174, y: 100, w: 348, h: 112 },
      accent: PALETTE.amber
    },
    {
      id: 4,
      tag: 'RUNG 04 · SEED CRYSTAL & SILICON',
      statusText: 'GATE-SIM & ECP5 PASS · 383 B COLD-BOOT',
      statusClass: 'is-verified',
      title: 'Seed-Crystal Boot & Silicon Co-Design (ORESSD01)',
      shortTitle: 'Seed-Crystal Silicon Co-Design',
      subSummary: '383 B seed · 233.86 MHz ECP5 · INV-9',
      mobileFocusSummary: '383 B seed · 233.86 MHz · 0 leaks',
      desc: '383 B ORESSD01 cold-boot (stage1 == stage2), Yosys 2,026-cell gate-level SAT + Verilator equivalence (illegal_grants=0), and open Lattice ECP5-85F bitstream (233.86 MHz). Physical FPGA USB flash & tape-out: NOT_RUN.',
      metrics: [
        { label: 'BOOTSTRAP SEED', val: '383 B · stage1==stage2' },
        { label: 'ECP5 BITSTREAM', val: '302,665 B · 233.86 MHz' },
        { label: 'GATE-LEVEL SAT', val: '7 faults caught · 0 leak' }
      ],
      desktopCam: { zoom: 2.1, panX: -325, panY: 120 },
      desktopBox: { x: -505, y: 53, w: 340, h: 162 },
      mobileCam: { zoom: 1.05, panX: 0, panY: 92 },
      mobileBox: { x: -174, y: 228, w: 348, h: 112 },
      accent: PALETTE.indigo
    }
  ];

  var DESKTOP_DIE_BOX = { x: -136, y: -96, w: 272, h: 192 };
  var MOBILE_DIE_BOX = { x: -174, y: -34, w: 348, h: 118 };

  var DIE_INFO = {
    tag: 'CENTER SILICON · DGX SPARK GB10',
    statusText: 'BLACKWELL SM121 · XID_DELTA=0',
    statusClass: 'is-verified',
    title: 'NVIDIA DGX Spark Grace Blackwell GB10 (Zero CUDA)',
    desc: 'Direct VFIO userspace command ring driving all 48 SMs and Blackwell SM121 tensor cores with zero NVIDIA kernel driver, zero C, and zero Python. Tap or click again to zoom back out.',
    metrics: [
      { label: 'OMMA / NVFP4 PEAK', val: '991.23 / 941.17 TF' },
      { label: 'CPU-GPU RING', val: '10 us · 48 SMs' },
      { label: 'KERNEL FAULTS', val: 'XID_DELTA=0 · 0 nv.ko' }
    ],
    accent: PALETTE.cyan
  };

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
    var target = (((t % 1) + 1) % 1) * total;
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

    var zoomReadout = document.getElementById('fwz-zoom-readout');
    var lodBadge = document.getElementById('fwz-lod-badge');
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
    var flywheelCards = Array.prototype.slice.call(
      document.querySelectorAll('[data-flywheel-card]')
    );

    var prefersReducedMotion =
      window.matchMedia &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    var state = {
      isMobile: false,
      zoom: 1.0,
      targetZoom: 1.0,
      panX: 0,
      panY: 0,
      targetPanX: 0,
      targetPanY: 0,
      activeRung: 0,
      dieFocused: false,
      hoverRung: -1,
      hoverDie: false,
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

    function worldSize() {
      return state.isMobile
        ? { w: MOBILE_WORLD_W, h: MOBILE_WORLD_H }
        : { w: DESKTOP_WORLD_W, h: DESKTOP_WORLD_H };
    }

    function rungBox(rung) {
      return state.isMobile ? rung.mobileBox : rung.desktopBox;
    }

    function dieBox() {
      return state.isMobile ? MOBILE_DIE_BOX : DESKTOP_DIE_BOX;
    }

    function baseScale() {
      var ws = worldSize();
      return Math.min(state.cssWidth / ws.w, state.cssHeight / ws.h);
    }

    function isZoomedIn() {
      return state.activeRung !== 0 || state.dieFocused || state.targetZoom > 1.03;
    }

    function clampPan(px, py) {
      if (state.isMobile) {
        return { x: clamp(px, -32, 32), y: clamp(py, -140, 140) };
      }
      return { x: clamp(px, -460, 460), y: clamp(py, -230, 230) };
    }

    function screenToWorld(clientX, clientY) {
      var rect = canvas.getBoundingClientRect();
      var sx = clientX - rect.left;
      var sy = clientY - rect.top;
      var s = baseScale() * state.zoom;
      return {
        x: (sx - rect.width * 0.5) / s + state.panX,
        y: (sy - rect.height * 0.5) / s + state.panY
      };
    }

    function syncCanvasSize() {
      var rect = viewport.getBoundingClientRect();
      var w = Math.max(280, Math.round(rect.width));
      var mobileNow = w < 720;
      var h = mobileNow
        ? Math.min(736, Math.max(640, Math.round(w * 1.96)))
        : Math.min(540, Math.max(440, Math.round(w * 0.48)));
      var dpr = Math.min(window.devicePixelRatio || 1, 2.5);

      if (mobileNow !== state.isMobile) {
        state.isMobile = mobileNow;
        if (state.activeRung >= 1 && state.activeRung <= 4) {
          var cam = mobileNow
            ? RUNGS[state.activeRung].mobileCam
            : RUNGS[state.activeRung].desktopCam;
          state.targetZoom = cam.zoom;
          state.targetPanX = cam.panX;
          state.targetPanY = cam.panY;
        } else if (state.dieFocused) {
          state.targetZoom = mobileNow ? 1.05 : 2.35;
          state.targetPanX = 0;
          state.targetPanY = mobileNow ? 18 : 0;
        }
      }

      state.cssWidth = w;
      state.cssHeight = h;
      state.dpr = dpr;
      canvas.style.height = h + 'px';
      if (
        canvas.width !== Math.round(w * dpr) ||
        canvas.height !== Math.round(h * dpr)
      ) {
        canvas.width = Math.round(w * dpr);
        canvas.height = Math.round(h * dpr);
      }
    }

    function announce(msg) {
      if (statusLive) {
        statusLive.textContent = msg;
      }
    }

    function applyHud(info) {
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
    }

    function updateReadouts() {
      var zoomed = isZoomedIn();
      canvas.classList.toggle('is-zoomed', zoomed);
      if (zoomReadout) {
        if (state.isMobile) {
          zoomReadout.textContent = zoomed ? 'TAP TO ZOOM OUT' : 'TAP TO INSPECT';
        } else {
          zoomReadout.textContent = zoomed
            ? state.zoom.toFixed(2) + 'x · CLICK TO ZOOM OUT'
            : '1.00x · CLICK TO ZOOM IN';
        }
      }
      if (lodBadge) {
        if (!zoomed) {
          lodBadge.textContent = 'BENCH OVERVIEW';
        } else if (state.dieFocused) {
          lodBadge.textContent = 'GB10 SM121 DIE';
        } else if (state.activeRung >= 1) {
          lodBadge.textContent = 'RUNG 0' + state.activeRung + ' CLOSE-UP';
        } else {
          lodBadge.textContent = 'CLOSE-UP VIEW';
        }
      }
    }

    function resetToOverview(shouldAnnounce) {
      state.activeRung = 0;
      state.dieFocused = false;
      state.targetZoom = 1.0;
      state.targetPanX = 0;
      state.targetPanY = 0;
      flywheelCards.forEach(function (card) {
        card.classList.remove('is-focused');
      });
      applyHud(RUNGS[0]);
      if (shouldAnnounce) {
        announce('Zoomed back out to full 4-stage overview.');
      }
      scheduleFrame();
    }

    function focusRung(rungId, shouldAnnounce) {
      var id = clamp(rungId, 0, 4);
      if (id === 0) {
        resetToOverview(shouldAnnounce);
        return;
      }
      var info = RUNGS[id];
      var cam = state.isMobile ? info.mobileCam : info.desktopCam;
      state.activeRung = id;
      state.dieFocused = false;
      state.targetZoom = cam.zoom;
      state.targetPanX = cam.panX;
      state.targetPanY = cam.panY;

      flywheelCards.forEach(function (card) {
        var cId = parseInt(card.getAttribute('data-flywheel-card') || '0', 10);
        card.classList.toggle('is-focused', cId === id);
      });

      applyHud(info);
      if (shouldAnnounce) {
        announce('Zoomed into ' + info.tag + '. Click again to zoom back out.');
      }
      scheduleFrame();
    }

    function focusDie(shouldAnnounce) {
      state.activeRung = 0;
      state.dieFocused = true;
      state.targetZoom = state.isMobile ? 1.05 : 2.35;
      state.targetPanX = 0;
      state.targetPanY = state.isMobile ? 18 : 0;
      flywheelCards.forEach(function (card) {
        card.classList.remove('is-focused');
      });
      applyHud(DIE_INFO);
      if (shouldAnnounce) {
        announce('Zoomed into Blackwell SM121 / DGX Spark GB10 chip. Click again to zoom back out.');
      }
      scheduleFrame();
    }

    function toggleRung(rungId) {
      if (isZoomedIn()) {
        resetToOverview(true);
      } else {
        focusRung(rungId, true);
      }
    }

    function hitTestRung(worldX, worldY) {
      for (var i = 1; i <= 4; i++) {
        var b = rungBox(RUNGS[i]);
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

    function hitTestDie(worldX, worldY) {
      var b = dieBox();
      return (
        worldX >= b.x &&
        worldX <= b.x + b.w &&
        worldY >= b.y &&
        worldY <= b.y + b.h
      );
    }

    function drawSubstrate(ctx, lod2) {
      var ws = worldSize();
      ctx.fillStyle = PALETTE.bgBase;
      ctx.fillRect(-ws.w, -ws.h, ws.w * 2, ws.h * 2);

      // Warm Twilight Workshop ambient lantern glow over deep slate-blue bench
      var grad = ctx.createRadialGradient(0, -18, 18, 0, 0, state.isMobile ? 330 : 480);
      grad.addColorStop(0, 'rgba(251, 191, 36, 0.12)');
      grad.addColorStop(0.32, 'rgba(245, 158, 11, 0.075)');
      grad.addColorStop(0.65, 'rgba(56, 189, 248, 0.045)');
      grad.addColorStop(1, 'rgba(12, 18, 30, 0)');
      ctx.fillStyle = grad;
      ctx.fillRect(-ws.w * 0.65, -ws.h * 0.65, ws.w * 1.3, ws.h * 1.3);

      var step = state.isMobile ? 32 : 40;
      var gxMax = Math.ceil(ws.w * 0.65);
      var gyMax = Math.ceil(ws.h * 0.65);
      ctx.strokeStyle = 'rgba(42, 56, 82, 0.42)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (var gx = -gxMax; gx <= gxMax; gx += step) {
        ctx.moveTo(gx, -gyMax);
        ctx.lineTo(gx, gyMax);
      }
      for (var gy = -gyMax; gy <= gyMax; gy += step) {
        ctx.moveTo(-gxMax, gy);
        ctx.lineTo(gxMax, gy);
      }
      ctx.stroke();

      if (lod2 > 0.05) {
        ctx.strokeStyle = 'rgba(251, 191, 36, ' + (0.065 * lod2).toFixed(3) + ')';
        ctx.lineWidth = 0.6;
        ctx.beginPath();
        for (var fx = -gxMax; fx <= gxMax; fx += 12) {
          ctx.moveTo(fx, -gyMax);
          ctx.lineTo(fx, gyMax);
        }
        for (var fy = -gyMax; fy <= gyMax; fy += 12) {
          ctx.moveTo(-gxMax, fy);
          ctx.lineTo(gxMax, fy);
        }
        ctx.stroke();
      }

      if (!state.isMobile) {
        ctx.strokeStyle = PALETTE.borderStrong;
        ctx.lineWidth = 1.4;
        drawChamferRect(ctx, -545, -245, 1090, 490, 18);
        ctx.stroke();

        // Warm amber workshop bench corner ticks
        ctx.strokeStyle = 'rgba(245, 158, 11, 0.55)';
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.moveTo(-527, -245);
        ctx.lineTo(-495, -245);
        ctx.moveTo(495, -245);
        ctx.lineTo(527, -245);
        ctx.moveTo(-527, 245);
        ctx.lineTo(-495, 245);
        ctx.moveTo(495, 245);
        ctx.lineTo(527, 245);
        ctx.stroke();
      }
    }

    function drawDesktopBuses(ctx, t, lod2) {
      var loopPaths = [
        { pts: [[-165, -134], [0, -172], [165, -134]], color: PALETTE.cyan, speed: 0.28, phase: 0.0 },
        { pts: [[335, -53], [395, 0], [335, 53]], color: PALETTE.phosphor, speed: 0.31, phase: 0.25 },
        { pts: [[165, 134], [0, 172], [-165, 134]], color: PALETTE.amber, speed: 0.28, phase: 0.5 },
        { pts: [[-335, 53], [-395, 0], [-335, -53]], color: PALETTE.indigo, speed: 0.31, phase: 0.75 }
      ];
      var radialBuses = [
        { pts: [[-136, -64], [-185, -88]], color: PALETTE.cyan, phase: 0.1 },
        { pts: [[136, -64], [185, -88]], color: PALETTE.phosphor, phase: 0.35 },
        { pts: [[136, 64], [185, 88]], color: PALETTE.amber, phase: 0.6 },
        { pts: [[-136, 64], [-185, 88]], color: PALETTE.indigo, phase: 0.85 }
      ];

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

      ctx.save();
      ctx.font = '700 8.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'center';
      ctx.fillStyle = PALETTE.cyan;
      ctx.fillText('VERIFIED .OMP + KILLED NEG_CTRL_* -> BOUNTY MESH', 0, -184);
      ctx.fillStyle = PALETTE.amber;
      ctx.fillText('INV-1..9 + QMD SCOREBOARD -> ORESSD01 CO-DESIGN', 0, 192);
      ctx.restore();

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

    function drawMobileBuses(ctx, t) {
      var verticalSegs = [
        { pts: [[0, -178], [0, -162]], color: PALETTE.cyan, phase: 0.0 },
        { pts: [[0, -50], [0, -34]], color: PALETTE.phosphor, phase: 0.25 },
        { pts: [[0, 84], [0, 100]], color: PALETTE.amber, phase: 0.5 },
        { pts: [[0, 212], [0, 228]], color: PALETTE.indigo, phase: 0.75 }
      ];
      // Outer return rail on right edge from Rung 4 back to Rung 1 (stays well inside 392w even at 1.05x)
      var returnRail = [[174, 284], [183, 284], [183, -234], [174, -234]];

      verticalSegs.forEach(function (seg) {
        ctx.save();
        ctx.strokeStyle = seg.color;
        ctx.lineWidth = 2.5;
        ctx.beginPath();
        ctx.moveTo(seg.pts[0][0], seg.pts[0][1]);
        ctx.lineTo(seg.pts[1][0], seg.pts[1][1]);
        ctx.stroke();
        var p = pointOnPolyline(seg.pts, t * 0.9 + seg.phase);
        ctx.fillStyle = seg.color;
        ctx.beginPath();
        ctx.arc(p[0], p[1], 3.2, 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      });

      ctx.save();
      ctx.strokeStyle = 'rgba(245, 158, 11, 0.52)';
      ctx.lineWidth = 1.6;
      ctx.setLineDash([5, 4]);
      ctx.lineDashOffset = -t * 24;
      ctx.beginPath();
      ctx.moveTo(returnRail[0][0], returnRail[0][1]);
      for (var i = 1; i < returnRail.length; i++) {
        ctx.lineTo(returnRail[i][0], returnRail[i][1]);
      }
      ctx.stroke();
      ctx.setLineDash([]);
      var rp = pointOnPolyline(returnRail, t * 0.22);
      ctx.fillStyle = PALETTE.amberWarm;
      ctx.beginPath();
      ctx.arc(rp[0], rp[1], 3.5, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();
    }

    function drawCenterDie(ctx, t, lod2, lod3) {
      var b = dieBox();
      var x = b.x;
      var y = b.y;
      var w = b.w;
      var h = b.h;
      var active = state.dieFocused || state.hoverDie;
      var dimmed = isZoomedIn() && !state.dieFocused;
      var baseAlpha = dimmed ? (state.isMobile ? 0.42 : 0.62) : 1;

      ctx.save();
      ctx.globalAlpha = baseAlpha;
      if (active) {
        ctx.shadowColor = state.dieFocused ? PALETTE.amberWarm : PALETTE.cyan;
        ctx.shadowBlur = state.dieFocused ? 20 : 12;
      }
      ctx.fillStyle = state.dieFocused ? PALETTE.bgElevated : PALETTE.bgSurface;
      ctx.strokeStyle = state.dieFocused ? PALETTE.amberWarm : PALETTE.cyan;
      ctx.lineWidth = state.dieFocused ? 2.4 : 1.7;
      drawChamferRect(ctx, x, y, w, h, 12);
      ctx.fill();
      ctx.stroke();
      ctx.shadowBlur = 0;

      if (state.isMobile) {
        ctx.fillStyle = state.dieFocused ? PALETTE.amberWarm : PALETTE.cyan;
        ctx.font = '700 10.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.textAlign = 'left';
        ctx.fillText('DGX SPARK GB10 · SM121', x + 16, y + 22, w - 102);

        ctx.fillStyle = state.dieFocused ? PALETTE.amberWarm : PALETTE.inkSecondary;
        ctx.font = '700 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.textAlign = 'right';
        ctx.fillText(state.dieFocused ? 'ZOOM OUT' : 'TAP', x + w - 16, y + 22);
        ctx.textAlign = 'center';
      } else {
        ctx.fillStyle = state.dieFocused ? PALETTE.amberWarm : PALETTE.cyan;
        ctx.font = '700 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('DGX SPARK GB10 · BLACKWELL SM121', 0, y + 19, w - 24);
      }

      var cols = state.isMobile ? 6 : 4;
      var rows = state.isMobile ? 2 : 3;
      var gap = 5;
      var gridX = x + 16;
      var gridY = y + (state.isMobile ? 32 : 29);
      var tileW = (w - 32 - (cols - 1) * gap) / cols;
      var tileH = (h - (state.isMobile ? 66 : 76) - (rows - 1) * gap) / rows;

      for (var r = 0; r < rows; r++) {
        for (var c = 0; c < cols; c++) {
          var tx = gridX + c * (tileW + gap);
          var ty = gridY + r * (tileH + gap);
          var pulse = 0.5 + 0.5 * Math.sin(t * 2.4 + r * 0.9 + c * 1.1);
          ctx.fillStyle = PALETTE.bgCard;
          ctx.strokeStyle =
            pulse > 0.78
              ? 'rgba(251, 191, 36, 0.75)'
              : pulse > 0.55
                ? 'rgba(52, 211, 153, 0.65)'
                : 'rgba(56, 189, 248, 0.35)';
          ctx.lineWidth = 1;
          drawRoundedRect(ctx, tx, ty, tileW, tileH, 3);
          ctx.fill();
          ctx.stroke();

          if (lod3 > 0.05) {
            ctx.fillStyle = 'rgba(246, 241, 231, ' + (0.85 * lod3).toFixed(3) + ')';
            ctx.font = '600 6px ui-monospace, SFMono-Regular, Menlo, monospace';
            ctx.textAlign = 'center';
            ctx.fillText('SM' + (r * cols + c), tx + tileW * 0.5, ty + tileH * 0.62);
          } else if (lod2 > 0.1 || state.isMobile) {
            ctx.fillStyle = 'rgba(216, 210, 198, 0.72)';
            ctx.font = '600 7px ui-monospace, SFMono-Regular, Menlo, monospace';
            ctx.textAlign = 'center';
            ctx.fillText('TC-' + (r * cols + c), tx + tileW * 0.5, ty + tileH * 0.62);
          }
        }
      }

      ctx.fillStyle = PALETTE.bgBase;
      ctx.strokeStyle = state.dieFocused ? PALETTE.amber : PALETTE.borderSubtle;
      ctx.lineWidth = 1;
      drawRoundedRect(ctx, x + 14, y + h - 30, w - 28, 22, 4);
      ctx.fill();
      ctx.stroke();

      ctx.fillStyle = PALETTE.phosphor;
      ctx.font = state.isMobile
        ? '700 9.5px ui-monospace, SFMono-Regular, Menlo, monospace'
        : '700 9px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'center';
      ctx.fillText('991.23 TF OMMA · 941.17 TF NVFP4 · XID=0', 0, y + h - 15.5, w - 40);
      ctx.restore();
    }

    function drawRungBay(ctx, rung, t, lod2, lod3) {
      var b = rungBox(rung);
      var isSelected = state.activeRung === rung.id;
      var isHovered = state.hoverRung === rung.id;
      var dimmed = isZoomedIn() && !isSelected;
      var baseAlpha = dimmed ? (state.isMobile ? 0.42 : 0.62) : 1;

      ctx.save();
      ctx.globalAlpha = baseAlpha;
      if (isSelected || isHovered) {
        ctx.shadowColor = isSelected ? PALETTE.amberWarm : rung.accent;
        ctx.shadowBlur = isSelected ? 18 : 10;
      }

      ctx.fillStyle = isSelected ? PALETTE.bgElevated : PALETTE.bgCard;
      ctx.strokeStyle = rung.accent;
      ctx.lineWidth = isSelected ? 2.4 : 1.5;
      drawRoundedRect(ctx, b.x, b.y, b.w, b.h, 8);
      ctx.fill();
      ctx.stroke();
      ctx.shadowBlur = 0;

      ctx.fillStyle = rung.accent;
      ctx.fillRect(b.x + 12, b.y + 1, b.w - 24, 2.5);

      var ledPulse = 0.65 + 0.35 * Math.sin(t * 3 + rung.id);
      ctx.fillStyle = rung.id === 3 ? PALETTE.amber : PALETTE.phosphor;
      ctx.globalAlpha = baseAlpha * ledPulse;
      ctx.beginPath();
      ctx.arc(b.x + b.w - 16, b.y + 20, 4, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = baseAlpha;

      ctx.fillStyle = rung.accent;
      ctx.font = state.isMobile
        ? '700 10px ui-monospace, SFMono-Regular, Menlo, monospace'
        : '700 10px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'left';
      ctx.fillText(
        'RUNG 0' + rung.id + ' · ' + rung.tag.split('·')[1].trim(),
        b.x + 16,
        b.y + 24,
        state.isMobile ? b.w - 104 : b.w - 44
      );

      ctx.fillStyle = PALETTE.inkPrimary;
      ctx.font = state.isMobile
        ? '700 15.5px Inter, ui-sans-serif, system-ui, sans-serif'
        : '700 14.5px Inter, ui-sans-serif, system-ui, sans-serif';
      ctx.fillText(rung.shortTitle, b.x + 16, b.y + (state.isMobile ? 47 : 45), b.w - 32);

      if (state.isMobile) {
        // Right-aligned action hint in header row (well clear of tag & LED dot)
        ctx.fillStyle = isSelected ? PALETTE.amberWarm : rung.accent;
        ctx.font = '700 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.textAlign = 'right';
        ctx.fillText(isSelected ? 'ZOOM OUT' : 'TAP', b.x + b.w - 28, b.y + 24);
        ctx.textAlign = 'left';

        // Full-width, high-legibility mobile readout pill (zero text collision)
        ctx.fillStyle = PALETTE.bgBase;
        ctx.strokeStyle = isSelected ? rung.accent : PALETTE.borderSubtle;
        ctx.lineWidth = 1;
        drawRoundedRect(ctx, b.x + 14, b.y + 59, b.w - 28, 39, 6);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = isSelected ? PALETTE.inkPrimary : PALETTE.inkSecondary;
        ctx.font = '600 11px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(
          isSelected ? rung.mobileFocusSummary : rung.subSummary,
          b.x + 24,
          b.y + 82,
          b.w - 48
        );
        ctx.restore();
        return;
      }

      // Desktop detailed sub-bay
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

      ctx.fillStyle = PALETTE.inkSecondary;
      ctx.font = '600 9.5px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillText(rung.subSummary, subX + 10, subY + 18, subW - 20);

      var labels = [
        rung.metrics[0].val,
        rung.metrics[1].val,
        rung.metrics[2].val
      ];
      var bw = (subW - 32) / 3;
      var bh = subH - 34;
      var by = subY + 26;
      for (var i = 0; i < 3; i++) {
        var bx = subX + 8 + i * (bw + 8);
        ctx.fillStyle = PALETTE.bgCard;
        ctx.strokeStyle = i === 1 ? rung.accent : PALETTE.borderStrong;
        ctx.lineWidth = 0.9;
        drawRoundedRect(ctx, bx, by, bw, bh, 3);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = PALETTE.inkMuted;
        ctx.font = '700 7px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(rung.metrics[i].label.slice(0, 14), bx + 6, by + 14, bw - 12);
        ctx.fillStyle = PALETTE.inkPrimary;
        ctx.font = '600 7.5px ui-monospace, SFMono-Regular, Menlo, monospace';
        ctx.fillText(labels[i].slice(0, 15), bx + 6, by + 29, bw - 12);

        if (lod3 > 0.05) {
          ctx.fillStyle = PALETTE.amberWarm;
          ctx.globalAlpha = baseAlpha * 0.88 * lod3;
          ctx.font = '600 6px ui-monospace, SFMono-Regular, Menlo, monospace';
          ctx.fillText('CLICK TO ZOOM OUT', bx + 6, by + bh - 6, bw - 12);
          ctx.globalAlpha = baseAlpha;
        }
      }

      if (lod2 > 0.1) {
        var pulseX = subX + 8 + ((t * 44) % (subW - 24));
        ctx.fillStyle = PALETTE.amberWarm;
        ctx.globalAlpha = baseAlpha * 0.7 * lod2;
        ctx.fillRect(pulseX, by + bh - 2, 16, 2);
        ctx.globalAlpha = baseAlpha;
      }

      ctx.restore();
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

      var lod2 = smoothstep(1.1, 1.6, state.zoom);
      var lod3 = smoothstep(1.75, 2.3, state.zoom);

      drawSubstrate(ctx, lod2);
      if (state.isMobile) {
        drawMobileBuses(ctx, state.simTime);
      } else {
        drawDesktopBuses(ctx, state.simTime, lod2);
      }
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

    // Pointer click-to-toggle zoom (and drag-to-pan only when zoomed in)
    canvas.addEventListener('pointerdown', function (ev) {
      if (ev.button !== 0 && ev.pointerType === 'mouse') {
        return;
      }
      state.dragging = true;
      state.dragMoved = false;
      state.dragStartX = ev.clientX;
      state.dragStartY = ev.clientY;
      state.dragOriginPanX = state.targetPanX;
      state.dragOriginPanY = state.targetPanY;
      if (isZoomedIn()) {
        canvas.classList.add('is-dragging');
        if (canvas.setPointerCapture) {
          try {
            canvas.setPointerCapture(ev.pointerId);
          } catch (_) {}
        }
      }
    });

    canvas.addEventListener('pointermove', function (ev) {
      if (state.dragging) {
        var dx = ev.clientX - state.dragStartX;
        var dy = ev.clientY - state.dragStartY;
        var threshold = ev.pointerType === 'touch' ? 10 : 6;
        if (Math.hypot(dx, dy) > threshold) {
          state.dragMoved = true;
        }
        if (isZoomedIn() && state.dragMoved) {
          var s = baseScale() * state.targetZoom;
          var clamped = clampPan(
            state.dragOriginPanX - dx / s,
            state.dragOriginPanY - dy / s
          );
          state.targetPanX = clamped.x;
          state.targetPanY = clamped.y;
          scheduleFrame();
        }
      } else if (ev.pointerType === 'mouse') {
        var w = screenToWorld(ev.clientX, ev.clientY);
        var hit = hitTestRung(w.x, w.y);
        var onDie = hit === -1 && hitTestDie(w.x, w.y);
        if (hit !== state.hoverRung || onDie !== state.hoverDie) {
          state.hoverRung = hit;
          state.hoverDie = onDie;
          canvas.style.cursor =
            hit !== -1 || onDie || isZoomedIn() ? 'pointer' : 'default';
          scheduleFrame();
        }
      }
    });

    function releaseDragState(ev) {
      state.dragging = false;
      canvas.classList.remove('is-dragging');
      if (canvas.releasePointerCapture && ev && typeof ev.pointerId === 'number') {
        try {
          if (!canvas.hasPointerCapture || canvas.hasPointerCapture(ev.pointerId)) {
            canvas.releasePointerCapture(ev.pointerId);
          }
        } catch (_) {}
      }
    }

    function endDrag(ev) {
      if (!state.dragging) {
        return;
      }
      var wasMoved = state.dragMoved;
      releaseDragState(ev);
      if (!wasMoved) {
        // Pure 1-click toggle: if already zoomed in, click anywhere zooms back out.
        if (isZoomedIn()) {
          resetToOverview(true);
          return;
        }
        var w = screenToWorld(ev.clientX, ev.clientY);
        var hit = hitTestRung(w.x, w.y);
        if (hit !== -1) {
          focusRung(hit, true);
        } else if (hitTestDie(w.x, w.y)) {
          focusDie(true);
        } else {
          focusDie(true);
        }
      }
    }

    function cancelDrag(ev) {
      if (!state.dragging) {
        return;
      }
      state.dragMoved = true;
      releaseDragState(ev);
    }

    canvas.addEventListener('pointerup', endDrag);
    canvas.addEventListener('pointercancel', cancelDrag);
    canvas.addEventListener('pointerleave', function () {
      if (state.hoverRung !== -1 || state.hoverDie) {
        state.hoverRung = -1;
        state.hoverDie = false;
        scheduleFrame();
      }
    });

    // Keyboard shortcuts when canvas viewport is focused
    viewport.addEventListener('keydown', function (ev) {
      if (ev.isComposing) {
        return;
      }
      if (ev.key === 'Escape' || ev.key === '0') {
        ev.preventDefault();
        resetToOverview(true);
      } else if (ev.key === '1' || ev.key === '2' || ev.key === '3' || ev.key === '4') {
        ev.preventDefault();
        var num = parseInt(ev.key, 10);
        if (state.activeRung === num && isZoomedIn()) {
          resetToOverview(true);
        } else {
          focusRung(num, true);
        }
      } else if (ev.key === 'Enter' || ev.key === ' ') {
        ev.preventDefault();
        if (isZoomedIn()) {
          resetToOverview(true);
        } else {
          focusDie(true);
        }
      }
    });

    // Clicking a rung card below the canvas toggles zoom to that rung
    flywheelCards.forEach(function (card) {
      card.addEventListener('click', function () {
        var cId = parseInt(card.getAttribute('data-flywheel-card') || '0', 10);
        if (cId >= 1 && cId <= 4) {
          if (state.activeRung === cId && isZoomedIn()) {
            resetToOverview(true);
          } else {
            focusRung(cId, true);
          }
        }
      });
    });

    window.addEventListener('resize', function () {
      scheduleFrame();
    });

    resetToOverview(false);
    scheduleFrame();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initFlywheelStage);
  } else {
    initFlywheelStage();
  }
})();
