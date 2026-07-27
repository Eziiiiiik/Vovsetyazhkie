// frontend/src/api.js

// ⚠️ ВАЖНО: Вставь сюда строку, которую скопировал из generate_auth.js
const MOCK_INIT_DATA = "user=%7B%22id%22%3A123456789%2C%22first_name%22%3A%22TestUser%22%7D&auth_date=1785157744&hash=7b748540e50381487ea1d8f729fefeaf74c1bd6387484b244e94ea4a25686211";

const API_URL = "http://localhost:3000/api";

function getHeaders() {
    return {
        "Content-Type": "application/json",
        "X-Telegram-Init-Data": MOCK_INIT_DATA,
    };
}

export const api = {
    async getProfile() {
        const res = await fetch(`${API_URL}/user/profile`, { headers: getHeaders() });
        if (!res.ok) throw new Error("Failed to load profile");
        return res.json();
    },

    async tap(count) {
        const now = Date.now();
        const res = await fetch(`${API_URL}/tap`, {
            method: "POST",
            headers: getHeaders(),
            body: JSON.stringify({
                taps_count: count,
                session_start: now - 1000,
                session_end: now,
            }),
        });
        if (!res.ok) throw new Error("Tap failed");
        return res.json();
    },

    async spin(betAmount, type) {
        const res = await fetch(`${API_URL}/game/spin`, {
            method: "POST",
            headers: getHeaders(),
            body: JSON.stringify({
                bet_amount: betAmount,
                spin_type: type,
            }),
        });
        if (!res.ok) throw new Error("Spin failed");
        return res.json();
    },
};