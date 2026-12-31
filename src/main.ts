import { createApp } from "vue";
import { createPinia } from "pinia";
import { NConfigProvider, darkTheme } from "naive-ui";
import App from "./App.vue";
import "./styles/main.css";

// 启动异常直接显示在窗口里，避免出现无信息的白屏
function showFatal(title: string, detail: string) {
  const el = document.getElementById("app");
  if (!el) return;
  el.textContent = "";
  const box = document.createElement("div");
  box.setAttribute(
    "style",
    "padding:24px;font-family:'Microsoft YaHei',sans-serif;color:#1c2430;background:#fff;height:100vh;overflow:auto;"
  );
  const h = document.createElement("div");
  h.textContent = `⚠️ ${title}`;
  h.setAttribute("style", "font-size:16px;font-weight:600;color:#d9534f;margin-bottom:12px;");
  const pre = document.createElement("pre");
  pre.textContent = detail;
  pre.setAttribute(
    "style",
    "white-space:pre-wrap;word-break:break-all;font-size:12px;color:#5b6675;background:#f7f9fb;padding:12px;border-radius:8px;"
  );
  box.appendChild(h);
  box.appendChild(pre);
  el.appendChild(box);
}

window.addEventListener("error", (e) => {
  showFatal("页面脚本出错", `${e.message}\n${e.error instanceof Error ? e.error.stack ?? "" : ""}`);
});

window.addEventListener("unhandledrejection", (e) => {
  const reason = e.reason as { message?: string; stack?: string } | string;
  const detail =
    typeof reason === "string" ? reason : `${reason?.message ?? ""}\n${reason?.stack ?? ""}`;
  showFatal("异步操作出错", detail);
});

try {
  const app = createApp(App);
  app.use(createPinia());
  app.component("NConfigProvider", NConfigProvider);
  app.component("NDarkTheme", darkTheme);
  app.mount("#app");
} catch (e) {
  const err = e as Error;
  showFatal("应用启动失败", `${err?.message ?? e}\n${err?.stack ?? ""}`);
}
