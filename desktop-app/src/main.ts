import { invoke } from '@tauri-apps/api/core';

const serverIpInput = document.getElementById('serverIp') as HTMLInputElement;
const turnUserInput = document.getElementById('turnUser') as HTMLInputElement;
const turnPassInput = document.getElementById('turnPass') as HTMLInputElement;
const myPassInput = document.getElementById('myPass') as HTMLInputElement;
const myIdEl = document.getElementById('myId')!;
const hostStatusEl = document.getElementById('hostStatus')!;
const videoEl = document.getElementById('remoteVideo') as HTMLVideoElement;
const viewerEl = document.getElementById('viewer') as HTMLDivElement;

let ws: WebSocket | null = null;
let pc: RTCPeerConnection | null = null;
let myId = '';

serverIpInput.value = localStorage.getItem('serverIp') || '127.0.0.1';
turnUserInput.value = localStorage.getItem('turnUser') || 'remoto';
turnPassInput.value = localStorage.getItem('turnPass') || 'CambiaEstaClaveSegura2026';
myPassInput.value = localStorage.getItem('myPass') || Math.floor(100000 + Math.random() * 900000).toString();

async function initConnection() {
  const serverIp = serverIpInput.value.trim();
  const turnUser = turnUserInput.value.trim();
  const turnPass = turnPassInput.value.trim();
  const myPass = myPassInput.value.trim();

  localStorage.setItem('serverIp', serverIp);
  localStorage.setItem('turnUser', turnUser);
  localStorage.setItem('turnPass', turnPass);
  localStorage.setItem('myPass', myPass);

  if (ws) ws.close();

  hostStatusEl.textContent = 'Conectando al servidor...';
  ws = new WebSocket(`ws://${serverIp}:8080/ws`);

  ws.onopen = async () => {
    myId = await invoke<string>('start_host_mode', {
      serverIp,
      turnUser,
      turnPass,
      sessionPass: myPass,
    });
    myIdEl.textContent = myId;
    ws!.send(JSON.stringify({ type: 'register', from_id: myId, payload: {} }));
    hostStatusEl.textContent = 'Listo para recibir conexiones';
  };

  ws.onerror = () => {
    hostStatusEl.textContent = 'Error conectando al servidor. Revisa la IP.';
  };

  ws.onmessage = async (msg) => {
    const data = JSON.parse(msg.data);
    if (data.type === 'answer' && pc) {
      await pc.setRemoteDescription(new RTCSessionDescription(data.payload));
    } else if (data.type === 'ice' && pc) {
      await pc.addIceCandidate(new RTCIceCandidate(data.payload));
    } else if (data.type === 'error') {
      alert('Error remoto: ' + data.payload);
    }
  };
}

document.getElementById('saveServerBtn')!.addEventListener('click', initConnection);

document.getElementById('connectBtn')!.addEventListener('click', async () => {
  const targetId = (document.getElementById('remoteIdInput') as HTMLInputElement).value.trim();
  const password = (document.getElementById('remotePassInput') as HTMLInputElement).value;
  const serverIp = serverIpInput.value.trim();

  if (!targetId || !ws || ws.readyState !== WebSocket.OPEN) {
    alert('Primero conecta con tu servidor e introduce un ID remoto.');
    return;
  }

  pc = new RTCPeerConnection({
    iceServers: [
      {
        urls: [`stun:${serverIp}:3478`, `turn:${serverIp}:3478`],
        username: turnUserInput.value.trim(),
        credential: turnPassInput.value.trim(),
      },
    ],
  });

  pc.ontrack = (event) => {
    videoEl.srcObject = event.streams[0];
    viewerEl.style.display = 'block';
  };

  const controlChannel = pc.createDataChannel('control');
  setupInputListeners(videoEl, controlChannel);

  pc.onicecandidate = (e) => {
    if (e.candidate) {
      ws!.send(JSON.stringify({ type: 'ice', target_id: targetId, payload: e.candidate }));
    }
  };

  pc.addTransceiver('video', { direction: 'recvonly' });
  const offer = await pc.createOffer();
  await pc.setLocalDescription(offer);

  ws.send(JSON.stringify({
    type: 'offer',
    target_id: targetId,
    payload: { sdp: offer, password },
  }));
});

document.getElementById('disconnectBtn')!.addEventListener('click', () => {
  if (pc) pc.close();
  viewerEl.style.display = 'none';
});

function setupInputListeners(video: HTMLVideoElement, dc: RTCDataChannel) {
  const send = (payload: object) => {
    if (dc.readyState === 'open') dc.send(JSON.stringify(payload));
  };
  video.onmousemove = (e) => {
    const rect = video.getBoundingClientRect();
    send({ type: 'MouseMove', x: (e.clientX - rect.left) / rect.width, y: (e.clientY - rect.top) / rect.height });
  };
  video.onmousedown = (e) => send({ type: 'MouseDown', button: e.button === 2 ? 'right' : e.button === 1 ? 'middle' : 'left' });
  video.onmouseup = (e) => send({ type: 'MouseUp', button: e.button === 2 ? 'right' : e.button === 1 ? 'middle' : 'left' });
  video.oncontextmenu = (e) => e.preventDefault();
  window.onkeydown = (e) => {
    if (viewerEl.style.display === 'block') {
      e.preventDefault();
      send({ type: 'KeyPress', key: e.key });
    }
  };
}

initConnection();
