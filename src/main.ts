import { createApp } from "vue";
import { createPinia } from "pinia";
import { NConfigProvider, darkTheme } from "naive-ui";
import App from "./App.vue";
import "./styles/main.css";

const app = createApp(App);
app.use(createPinia());
app.component("NConfigProvider", NConfigProvider);
app.component("NDarkTheme", darkTheme);
app.mount("#app");
