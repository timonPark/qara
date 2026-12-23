import { existsSync } from "node:fs";
import { defineConfig, devices } from "@playwright/test";

// 이미 있는 환경 변수는 덮어쓰지 않는다.
if (existsSync("../.env")) process.loadEnvFile("../.env");

export default defineConfig({
  testDir: "./e2e",
  forbidOnly: true,
  reporter: "list",
  use: devices["Desktop Chrome"],
});
