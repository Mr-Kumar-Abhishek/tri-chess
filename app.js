(() => {
  const PLAYER_NAMES = ['White', 'Crimson', 'Obsidian'];
  const GLYPHS = {
    1: '♟',
    2: '♞',
    3: '♝',
    4: '♜',
    5: '♛',
    6: '♚',
  };
  const PLAYER_FILL = ['#ffffff', '#ff6b6b', '#58a6ff'];
  const PLAYER_STROKE = ['#111111', '#3b0a0a', '#091e3a'];

  let wasm = null;
  let selectedCell = null;
  let legalTargets = new Set();
  let mySeat = null; // null = hotseat, 0/1/2 = locked PvP seat
  let boardRotation = 0; // 0, 120, or 240 degrees
  let roomCode = null;
  let peer = null;
  let conns = [];
  let hostConn = null;

  const boardSvg = document.getElementById('boardSvg');
  const turnBanner = document.getElementById('turnBanner');
  const turnLinkInput = document.getElementById('turnLink');
  const moveListEl = document.getElementById('moveList');

  function cellGeom(sector, rank, file) {
    const deg = (d) => (d * Math.PI) / 180;
    const R = 232;
    const Rm = R * 0.52;
    const baseAngles = [90, -30, 210];
    const a = baseAngles[sector];

    const pBL = [R * Math.cos(deg(a + 30)), R * Math.sin(deg(a + 30))];
    const pBR = [R * Math.cos(deg(a - 30)), R * Math.sin(deg(a - 30))];
    const pBM = [(pBL[0] + pBR[0]) * 0.5, (pBL[1] + pBR[1]) * 0.5];
    const mL = [Rm * Math.cos(deg(a + 60)), Rm * Math.sin(deg(a + 60))];
    const mR = [Rm * Math.cos(deg(a - 60)), Rm * Math.sin(deg(a - 60))];
    const C = [0, 0];

    const bilerp = (q00, q10, q11, q01, u, v) => [
      (1 - u) * (1 - v) * q00[0] + u * (1 - v) * q10[0] + u * v * q11[0] + (1 - u) * v * q01[0],
      (1 - u) * (1 - v) * q00[1] + u * (1 - v) * q10[1] + u * v * q11[1] + (1 - u) * v * q01[1],
    ];

    const v0 = rank / 4;
    const v1 = (rank + 1) / 4;
    let pts;
    if (file < 4) {
      const u0 = file / 4;
      const u1 = (file + 1) / 4;
      pts = [
        bilerp(pBL, pBM, C, mL, u0, v0),
        bilerp(pBL, pBM, C, mL, u1, v0),
        bilerp(pBL, pBM, C, mL, u1, v1),
        bilerp(pBL, pBM, C, mL, u0, v1),
      ];
    } else {
      const u0 = (file - 4) / 4;
      const u1 = (file - 3) / 4;
      pts = [
        bilerp(pBM, pBR, mR, C, u0, v0),
        bilerp(pBM, pBR, mR, C, u1, v0),
        bilerp(pBM, pBR, mR, C, u1, v1),
        bilerp(pBM, pBR, mR, C, u0, v1),
      ];
    }
    const cx = (pts[0][0] + pts[1][0] + pts[2][0] + pts[3][0]) * 0.25;
    const cy = (pts[0][1] + pts[1][1] + pts[2][1] + pts[3][1]) * 0.25;
    return { pts, cx, cy };
  }

  function cellName(id) {
    const s = Math.floor(id / 32);
    const r = Math.floor((id % 32) / 8) + 1;
    const f = String.fromCharCode(97 + (id % 8));
    return `${PLAYER_NAMES[s][0]}:${f}${r}`;
  }

  function encodeMovesHex() {
    const n = wasm.tc_move_count();
    let hex = '';
    for (let i = 0; i < n; i++) {
      hex += wasm.tc_move_from(i).toString(16).padStart(2, '0');
      hex += wasm.tc_move_to(i).toString(16).padStart(2, '0');
    }
    return hex;
  }

  function applyMovesHex(hex) {
    wasm.tc_init();
    for (let i = 0; i + 3 < hex.length; i += 4) {
      const from = parseInt(hex.slice(i, i + 2), 16);
      const to = parseInt(hex.slice(i + 2, i + 4), 16);
      wasm.tc_make_move(from, to);
    }
  }

  function updateTurnLink() {
    const url = new URL(window.location.href);
    const hex = encodeMovesHex();
    if (hex) {
      url.searchParams.set('moves', hex);
    } else {
      url.searchParams.delete('moves');
    }
    url.searchParams.set('seat', String(wasm.tc_turn()));
    turnLinkInput.value = url.toString();
  }

  function render() {
    if (!wasm) return;
    const turn = wasm.tc_turn();
    const winner = wasm.tc_winner();
    const elim = wasm.tc_eliminated_mask();
    const check = wasm.tc_check_mask();

    for (let p = 0; p < 3; p++) {
      const el = document.getElementById(`badge${p}`);
      el.classList.toggle('active', winner < 0 && turn === p);
      el.classList.toggle('eliminated', (elim & (1 << p)) !== 0);
      el.textContent =
        PLAYER_NAMES[p] +
        ((check & (1 << p)) !== 0 ? ' (CHECK)' : '') +
        (mySeat === p ? ' ★' : '');
    }

    if (winner >= 0) {
      turnBanner.textContent = `🏆 ${PLAYER_NAMES[winner]} wins the 3-player match!`;
    } else {
      const seatHint = mySeat === null ? 'Hotseat' : `You: ${PLAYER_NAMES[mySeat]}`;
      turnBanner.textContent = `Turn: ${PLAYER_NAMES[turn]} · ${seatHint}`;
    }

    boardSvg.innerHTML = '';
    const boardGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    boardGroup.setAttribute('transform', `rotate(${boardRotation})`);
    boardSvg.appendChild(boardGroup);

    for (let s = 0; s < 3; s++) {
      for (let r = 0; r < 4; r++) {
        for (let f = 0; f < 8; f++) {
          const id = s * 32 + r * 8 + f;
          const { pts, cx, cy } = cellGeom(s, r, f);
          const poly = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
          poly.setAttribute('points', pts.map((p) => `${p[0].toFixed(1)},${p[1].toFixed(1)}`).join(' '));
          const isLight = (r + f) % 2 === 0;
          let fill = isLight ? '#d8c3a5' : '#6c584c';
          if (selectedCell === id) fill = '#f6bd60';
          else if (legalTargets.has(id)) fill = isLight ? '#90be6d' : '#43aa8b';
          poly.setAttribute('fill', fill);
          poly.setAttribute('stroke', '#1c1f24');
          poly.setAttribute('stroke-width', '1');
          poly.setAttribute('class', 'cell-poly');
          poly.addEventListener('click', () => onCellClick(id));
          boardGroup.appendChild(poly);

          const packed = wasm.tc_cell(id);
          if (packed !== 0) {
            const owner = packed >> 4;
            const kind = packed & 0xf;
            const txt = document.createElementNS('http://www.w3.org/2000/svg', 'text');
            txt.setAttribute('x', cx.toFixed(1));
            txt.setAttribute('y', cy.toFixed(1));
            if (boardRotation !== 0) {
              txt.setAttribute('transform', `rotate(${-boardRotation} ${cx.toFixed(1)} ${cy.toFixed(1)})`);
            }
            txt.setAttribute('class', 'piece-glyph');
            txt.setAttribute('fill', PLAYER_FILL[owner]);
            txt.setAttribute('stroke', PLAYER_STROKE[owner]);
            txt.setAttribute('stroke-width', '0.7');
            txt.textContent = GLYPHS[kind] || '?';
            boardGroup.appendChild(txt);
          } else if (legalTargets.has(id)) {
            const dot = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
            dot.setAttribute('cx', cx.toFixed(1));
            dot.setAttribute('cy', cy.toFixed(1));
            dot.setAttribute('r', '4');
            dot.setAttribute('fill', 'rgba(14,17,23,0.55)');
            dot.style.pointerEvents = 'none';
            boardGroup.appendChild(dot);
          }
        }
      }
    }

    const n = wasm.tc_move_count();
    moveListEl.innerHTML = '';
    for (let i = 0; i < n; i++) {
      const li = document.createElement('li');
      li.textContent = `${cellName(wasm.tc_move_from(i))} → ${cellName(wasm.tc_move_to(i))}`;
      moveListEl.appendChild(li);
    }
    updateTurnLink();
  }

  function broadcastState() {
    const payload = { type: 'sync', moves: encodeMovesHex() };
    if (hostConn && hostConn.open) {
      hostConn.send(payload);
    }
    for (const c of conns) {
      if (c.open) c.send(payload);
    }
  }

  function onCellClick(id) {
    if (!wasm || wasm.tc_winner() >= 0) return;
    const turn = wasm.tc_turn();
    if (mySeat !== null && mySeat !== turn) return;

    if (selectedCell !== null && legalTargets.has(id)) {
      if (wasm.tc_make_move(selectedCell, id) === 1) {
        selectedCell = null;
        legalTargets.clear();
        render();
        broadcastState();
        return;
      }
    }

    const packed = wasm.tc_cell(id);
    if (packed !== 0 && (packed >> 4) === turn) {
      selectedCell = id;
      legalTargets.clear();
      const count = wasm.tc_legal_moves_from(id);
      for (let i = 0; i < count; i++) {
        legalTargets.add(wasm.tc_legal_move_at(i));
      }
    } else {
      selectedCell = null;
      legalTargets.clear();
    }
    render();
  }

  function setupPvpRoom(code, seat) {
    roomCode = code;
    mySeat = seat;
    boardRotation = seat * 120;
    const pvpInfo = document.getElementById('pvpInfo');
    pvpInfo.classList.remove('hidden');
    document.getElementById('roomCode').textContent = code;
    document.getElementById('seatLabel').textContent = `${PLAYER_NAMES[seat]} (Player ${seat + 1})`;

    const base = window.location.href.split('?')[0];
    document.getElementById('linkCrimson').value = `${base}?room=${code}&seat=1`;
    document.getElementById('linkObsidian').value = `${base}?room=${code}&seat=2`;

    const peerStatus = document.getElementById('peerStatus');
    if (typeof Peer === 'undefined') {
      peerStatus.textContent = 'Offline (use Async Turn Link)';
      return;
    }

    const peerId = seat === 0 ? `tri-chess-${code}-host` : `tri-chess-${code}-p${seat}-${Math.random().toString(36).slice(2, 6)}`;
    peer = new Peer(peerId);
    peer.on('open', () => {
      if (seat === 0) {
        peerStatus.textContent = 'Host ready — share links!';
      } else {
        peerStatus.textContent = 'Connecting to host…';
        hostConn = peer.connect(`tri-chess-${code}-host`);
        hostConn.on('open', () => {
          peerStatus.textContent = 'Connected to PvP room';
          hostConn.send({ type: 'hello', seat });
        });
        hostConn.on('data', (msg) => {
          if (msg && msg.type === 'sync') {
            applyMovesHex(msg.moves || '');
            selectedCell = null;
            legalTargets.clear();
            render();
          }
        });
      }
    });
    peer.on('connection', (conn) => {
      conns.push(conn);
      peerStatus.textContent = `Connected (${conns.length} peer${conns.length > 1 ? 's' : ''})`;
      conn.on('open', () => conn.send({ type: 'sync', moves: encodeMovesHex() }));
      conn.on('data', (msg) => {
        if (msg && msg.type === 'sync') {
          applyMovesHex(msg.moves || '');
          for (const other of conns) {
            if (other !== conn && other.open) other.send(msg);
          }
          selectedCell = null;
          legalTargets.clear();
          render();
        }
      });
    });
    peer.on('error', () => {
      peerStatus.textContent = 'P2P unavailable — use Async Turn Link';
    });
  }

  async function boot() {
    const res = await fetch('./pkg/tri_chess_wasm.wasm');
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
    wasm.tc_init();

    const params = new URLSearchParams(window.location.search);
    if (params.get('moves')) {
      applyMovesHex(params.get('moves'));
    }
    if (params.get('room')) {
      const seat = Math.min(2, Math.max(0, parseInt(params.get('seat') || '1', 10) || 1));
      setupPvpRoom(params.get('room'), seat);
    } else if (params.get('seat') && params.get('moves')) {
      mySeat = Math.min(2, Math.max(0, parseInt(params.get('seat'), 10) || 0));
      boardRotation = mySeat * 120;
    }

    render();
  }

  document.getElementById('btnRotate')?.addEventListener('click', () => {
    boardRotation = (boardRotation + 120) % 360;
    render();
  });

  document.getElementById('btnCreateRoom').addEventListener('click', () => {
    const code = `TRI-${Math.random().toString(36).slice(2, 6).toUpperCase()}`;
    const url = new URL(window.location.href);
    url.searchParams.set('room', code);
    url.searchParams.set('seat', '0');
    window.history.replaceState({}, '', url.toString());
    setupPvpRoom(code, 0);
    render();
  });

  document.getElementById('btnHotseat').addEventListener('click', () => {
    mySeat = null;
    document.getElementById('pvpInfo').classList.add('hidden');
    render();
  });

  document.getElementById('btnNewGame').addEventListener('click', () => {
    if (!wasm) return;
    wasm.tc_init();
    selectedCell = null;
    legalTargets.clear();
    render();
    broadcastState();
  });

  document.querySelectorAll('[data-copy]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const input = document.getElementById(btn.dataset.copy);
      input.select();
      navigator.clipboard?.writeText(input.value);
      const old = btn.textContent;
      btn.textContent = 'Copied!';
      setTimeout(() => { btn.textContent = old; }, 1200);
    });
  });

  boot().catch((err) => {
    turnBanner.textContent = `WASM load error: ${err.message}`;
  });
})();
