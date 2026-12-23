import { existsSync } from "node:fs";
import { defineConfig, devices } from "@playwright/test";

// 이미 있는 환경 변수는 덮어쓰지 않는다.
if (existsSync("../.env")) process.loadEnvFile("../.env");

export default defineConfig({
  testDir: "./e2e",
  // 테스트마다 자기 서버와 화면을 띄우므로 한 파일 안에서도 동시에 돌 수 있다.
  fullyParallel: true,
  forbidOnly: true,
  reporter: "list",
  // 없는 요소를 기다리느라 테스트의 제한 시간(30초)을 다 쓰지 않는다.
  use: { ...devices["Desktop Chrome"], actionTimeout: 10_000 },
});
