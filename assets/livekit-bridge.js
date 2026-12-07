// Discordo — LiveKit interop bridge.
// Dioxus memanggil window.discordoVoice.* lewat document::eval().
// Tanpa LIVEKIT_URL, UI memakai simulasi Rust (tidak ada audio keluar).
(function () {
  let room = null;

  async function ensureRoom(url, token) {
    if (room) return room;
    const { Room } = await import("https://cdn.jsdelivr.net/npm/livekit-client@2/dist/livekit-client.esm.mjs");
    room = new Room({ adaptiveStream: true, dynacast: true });
    await room.connect(url, token);
    return room;
  }

  window.discordoVoice = {
    async join(url, token) {
      try {
        const r = await ensureRoom(url, token);
        await r.localParticipant.setMicrophoneEnabled(true);
        return { ok: true, sid: r.sid || "" };
      } catch (e) {
        return { ok: false, error: String(e) };
      }
    },
    async setMic(on) {
      if (!room) return { ok: false, error: "not-connected" };
      await room.localParticipant.setMicrophoneEnabled(!!on);
      return { ok: true };
    },
    async setCamera(on) {
      if (!room) return { ok: false, error: "not-connected" };
      await room.localParticipant.setCameraEnabled(!!on);
      return { ok: true };
    },
    async shareScreen(on) {
      if (!room) return { ok: false, error: "not-connected" };
      await room.localParticipant.setScreenShareEnabled(!!on);
      return { ok: true };
    },
    async leave() {
      if (room) { await room.disconnect(); room = null; }
      return { ok: true };
    },
    participants() {
      if (!room) return [];
      return [room.localParticipant, ...room.remoteParticipants.values()].map((p) => ({
        identity: p.identity,
        speaking: !!p.isSpeaking,
        mic: !!p.isMicrophoneEnabled,
      }));
    },
  };
})();
