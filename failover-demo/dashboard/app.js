// Dashboard flow:
// 1. Load the page and run this script.
// 2. Connect to the Gateway over WebSocket.
// 3. Receive "ready", then request a snapshot from the Collector.
// 4. Receive "snapshot_result" and update the dashboard.
// 5. Request another snapshot every 2 seconds while connected.
// 6. Refresh elapsed-time labels every second.
// 7. If disconnected, wait 2 seconds and reconnect.

"use strict";

(() => {
  // Settings

  const SNAPSHOT_INTERVAL_MS = 2000;
  const DISPLAY_INTERVAL_MS = 1000;
  const RECONNECT_DELAY_MS = 2000;
  const CONNECTION_TIMEOUT_MS = 8000;
  const HEARTBEAT_TIMEOUT_SECONDS = 8;
  const READING_TIMEOUT_SECONDS = 15;
  const CHART_GAP_MS = 15000;

  const BOARD_NAMES = {
    "796d88938875dc3c": "LILYGO",
    "796dd4a88575dc3c": "WROOM",
  };

  // Latest data received from the Collector

  let socket;
  let snapshot = null;
  let lastIncarnation = null;
  let lastReplyAt = 0;
  let restartMessage = "Resets when the Cell restarts";

  const decoder = new TextDecoder();

  // Small display helpers

  function element(id) {
    return document.getElementById(id);
  }

  function boardName(id, number) {
    if (number === 1 || number === 2) {
      return "NanoC6 " + number;
    }

    return BOARD_NAMES[id] || "Node " + id.slice(0, 8);
  }

  function showNotice(text = "") {
    element("detail").textContent = text;
    element("detail").hidden = !text;
  }

  function formatAge(seconds) {
    if (seconds < 60) {
      return `${seconds} s ago`;
    }

    if (seconds < 3600) {
      return `${Math.floor(seconds / 60)} min ago`;
    }

    return `${Math.floor(seconds / 3600)} h ago`;
  }

  // Gateway connection and Commands

  function requestSnapshot() {
    if (socket && socket.readyState === WebSocket.OPEN) {
      socket.send(
        JSON.stringify({
          type: "command",
          name: "snapshot",
        }),
      );
    }
  }

  function connect() {
    const url = new URL("./ws", location.href);
    url.protocol = location.protocol === "https:" ? "wss:" : "ws:";

    socket = new WebSocket(url);
    socket.onmessage = receiveMessage;

    socket.onclose = () => {
      element("connection").textContent = "Dashboard reconnecting…";
      element("connection").classList.remove("connected");

      render();
      setTimeout(connect, RECONNECT_DELAY_MS);
    };

    socket.onerror = () => socket.close();
  }

  function receiveMessage({ data }) {
    try {
      const message = JSON.parse(data);

      if (message.type === "ready") {
        element("connection").textContent = "Dashboard connected";
        element("connection").classList.add("connected");
        requestSnapshot();
      } else if (
        message.type === "command" &&
        message.name === "snapshot_result"
      ) {
        receiveSnapshot(message.payload);
      } else if (message.type === "error") {
        showNotice("Could not load readings. Trying again…");
      }
    } catch (_) {
      showNotice("Could not read the response. Trying again…");
    }
  }

  function receiveSnapshot(payload) {
    // Gateway reply payloads are base64-encoded bytes containing JSON.
    const bytes = Uint8Array.from(atob(payload), (char) => char.charCodeAt(0));
    snapshot = JSON.parse(decoder.decode(bytes));
    lastReplyAt = Date.now();

    const heartbeat = snapshot.heartbeat;

    if (heartbeat) {
      const incarnation = heartbeat.node + ":" + heartbeat.incarnation;

      if (lastIncarnation && lastIncarnation !== incarnation) {
        restartMessage =
          "Cell restarted on " +
          boardName(heartbeat.node, heartbeat.board_number);
      }

      lastIncarnation = incarnation;
    }

    showNotice();
    render();
  }

  // Update the page from the latest snapshot

  function render() {
    if (!snapshot) {
      return;
    }

    // Use the laptop's timestamp so a different browser clock does not affect ages.
    const elapsed = Math.max(0, Date.now() - lastReplyAt);
    const serverNow = snapshot.generated_ms + elapsed;

    renderCellStatus(serverNow, elapsed);
    renderReadings(serverNow);
  }

  function renderCellStatus(serverNow, elapsed) {
    const heartbeat = snapshot.heartbeat;
    const received = snapshot.heartbeat_received_ms;
    const age =
      received == null ? Infinity : Math.max(0, (serverNow - received) / 1000);

    const dashboardFresh =
      socket &&
      socket.readyState === WebSocket.OPEN &&
      elapsed < CONNECTION_TIMEOUT_MS;

    const fresh =
      !!heartbeat && age < HEARTBEAT_TIMEOUT_SECONDS && dashboardFresh;

    document.body.classList.toggle("active", !!fresh);
    document.body.classList.toggle("stale", !fresh);

    if (heartbeat) {
      const prefix = fresh ? "" : "Last seen: ";
      element("node").textContent =
        prefix + boardName(heartbeat.node, heartbeat.board_number);
    } else {
      element("node").textContent = "Waiting for sensor";
    }

    if (!dashboardFresh) {
      element("cellStatus").textContent = "Waiting for the laptop";
    } else if (fresh) {
      element("cellStatus").textContent = "Sensor is running";
    } else if (heartbeat) {
      element("cellStatus").textContent = "No recent heartbeat";
    } else {
      element("cellStatus").textContent = "No heartbeat yet";
    }

    if (heartbeat && received != null) {
      const time = new Date(received).toLocaleTimeString([], {
        hour: "2-digit",
        minute: "2-digit",
        second: "2-digit",
      });
      const ago = formatAge(Math.floor(age));

      element("lastHeartbeat").textContent = `Last heartbeat: ${time} · ${ago}`;
    } else {
      element("lastHeartbeat").textContent = "Last heartbeat: —";
    }

    element("counter").textContent = heartbeat ? heartbeat.counter : "—";
    element("restartNotice").textContent = restartMessage;
  }

  function renderReadings(serverNow) {
    const history = snapshot.history || [];
    const last = history.at(-1);

    if (!last) {
      element("temperature").textContent = "—";
      element("humidity").textContent = "—";
      element("lastReading").textContent = "Waiting for a reading";
      element("humidityLastReading").textContent = "Waiting for a reading";
      clearCharts();
      return;
    }

    element("temperature").textContent = last.reading.temperature_c.toFixed(1);
    element("humidity").textContent = last.reading.humidity_percent.toFixed(1);

    const seconds = Math.max(
      0,
      Math.floor((serverNow - last.received_ms) / 1000),
    );
    const suffix =
      seconds > READING_TIMEOUT_SECONDS ? " · no new readings" : "";
    const label = `Last reading ${seconds} s ago${suffix}`;

    element("lastReading").textContent = label;
    element("humidityLastReading").textContent = label;

    drawChart(history, "chart", "temperature_c", "°C");
    drawChart(history, "humidityChart", "humidity_percent", "%");
  }

  // Draw temperature and humidity history

  function clearCharts() {
    for (const id of ["chart", "humidityChart"]) {
      element(id).setAttribute("viewBox", "0 0 500 240");
      element(id).innerHTML =
        '<text x="250" y="120" text-anchor="middle">Waiting for a reading</text>';
    }
  }

  function drawChart(history, id, field, unit) {
    const svg = element(id);
    const namespace = "http://www.w3.org/2000/svg";
    const chartWidth = Math.max(320, Math.round(svg.clientWidth));
    const right = chartWidth - 20;

    svg.setAttribute("viewBox", `0 0 ${chartWidth} 240`);
    svg.replaceChildren();

    function add(tag, attributes, text) {
      const node = document.createElementNS(namespace, tag);

      for (const [name, value] of Object.entries(attributes)) {
        node.setAttribute(name, value);
      }

      if (text != null) {
        node.textContent = text;
      }

      svg.append(node);
      return node;
    }

    // Find the value range and the time range.
    const values = history.map((point) => point.reading[field]);
    let low = Math.floor(Math.min(...values) - 1);
    let high = Math.ceil(Math.max(...values) + 1);

    if (field === "humidity_percent") {
      low = Math.max(0, low);
      high = Math.min(100, high);
    }

    const first = history[0].received_ms;
    const last = history.at(-1).received_ms;
    const timeSpan = Math.max(1, last - first);

    const x = (point) =>
      65 + ((point.received_ms - first) / timeSpan) * (right - 65);
    const y = (point) =>
      200 - ((point.reading[field] - low) / (high - low)) * 175;

    // Draw grid lines and value labels.
    for (let i = 0; i < 4; i++) {
      const position = 25 + (i * 175) / 3;
      const label = (high - (i * (high - low)) / 3).toFixed(1) + unit;

      add("line", {
        x1: 65,
        y1: position,
        x2: right,
        y2: position,
        class: "grid",
      });

      add(
        "text",
        { x: 55, y: position + 4, "text-anchor": "end" },
        label,
      );
    }

    // Break the line at gaps or Cell restarts.
    let path = "";

    history.forEach((point, index) => {
      const previous = history[index - 1];
      const gap =
        !previous ||
        point.received_ms - previous.received_ms > CHART_GAP_MS ||
        point.reading.incarnation !== previous.reading.incarnation ||
        point.reading.node !== previous.reading.node;

      const instruction = gap ? "M" : "L";
      path += `${instruction}${x(point).toFixed(1)},${y(point).toFixed(1)} `;
    });

    add("path", { d: path, class: "curve" });

    // Mark the latest reading and label the start and end times.
    const latest = history.at(-1);
    const timeOptions = { hour: "2-digit", minute: "2-digit" };

    add("circle", { cx: x(latest), cy: y(latest), r: 4, class: "dot" });
    add(
      "text",
      { x: 65, y: 230 },
      new Date(first).toLocaleTimeString([], timeOptions),
    );
    add(
      "text",
      { x: right, y: 230, "text-anchor": "end" },
      new Date(last).toLocaleTimeString([], timeOptions),
    );
  }

  // Start polling, refresh the display, and open the connection.

  setInterval(requestSnapshot, SNAPSHOT_INTERVAL_MS);
  setInterval(render, DISPLAY_INTERVAL_MS);
  connect();
})();
