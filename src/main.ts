import "./app.css";
import App from "./App.svelte";
import { mount } from "svelte";

window.addEventListener("error", (e) => {
  const el = document.getElementById("app");
  if (el) el.innerHTML = `<div style="color:#e11d48;padding:24px;font-family:sans-serif;background:#0a0a0b;height:100vh">
    <h2 style="margin:0 0 8px;font-size:18px">Something went wrong</h2>
    <pre style="color:#a1a1aa;font-size:13px;white-space:pre-wrap">${e.message}</pre>
  </div>`;
});

window.addEventListener("unhandledrejection", (e) => {
  const el = document.getElementById("app");
  if (el) el.innerHTML = `<div style="color:#e11d48;padding:24px;font-family:sans-serif;background:#0a0a0b;height:100vh">
    <h2 style="margin:0 0 8px;font-size:18px">Request failed</h2>
    <pre style="color:#a1a1aa;font-size:13px;white-space:pre-wrap">${e.reason}</pre>
  </div>`;
});

let app: ReturnType<typeof mount>;
try {
  app = mount(App, { target: document.getElementById("app")! });
} catch (err) {
  const el = document.getElementById("app");
  if (el) el.innerHTML = `<div style="color:#e11d48;padding:24px;font-family:sans-serif;background:#0a0a0b;height:100vh">
    <h2 style="margin:0 0 8px;font-size:18px">Failed to load</h2>
    <pre style="color:#a1a1aa;font-size:13px;white-space:pre-wrap">${err}</pre>
  </div>`;
}

export default app;
