import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

// Tauri 期望的是固定端口，且开发期间通过环境变量区分 dev/build
const host = process.env.TAURI_DEV_HOST;

export default defineConfig(async () => ({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 不监听 Rust 代码变化，避免触发不必要的 HMR
      ignored: ["**/src-tauri/**"],
    },
  },
}));
