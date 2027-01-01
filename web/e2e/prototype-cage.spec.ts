import { expect, type Page } from "@playwright/test";
import { test } from "./fixtures";
import { documentOf, documentUrl, inside, openButton, openMadePrototype } from "./prototype-steps";
import { newEmail, signUp } from "./signup-steps";

/** 프로토타입 문서가 qara 와 바깥에 닿지 못하게 가두는 헤더. */
const CAGE = {
  "content-type": "text/html; charset=utf-8",
  "content-security-policy":
    "sandbox allow-scripts allow-forms; default-src 'none'; script-src 'unsafe-inline'; " +
    "style-src 'unsafe-inline'; img-src data:; font-src data:; form-action 'none'; " +
    "base-uri 'none'; frame-ancestors 'self'",
  "x-content-type-options": "nosniff",
  "referrer-policy": "no-referrer",
  "cache-control": "no-store",
};

test("프로토타입 문서 주소는 만든 HTML 을 가두는 헤더와 함께 준다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");

  const answer = await page.request.get(documentUrl(page, 1));

  expect(answer.status()).toBe(200);
  expect(await answer.text()).toBe(documentOf("달력"));
  expect(answer.headers()).toMatchObject(CAGE);
});

test("다른 계정의 프로토타입 문서는 없는 번호와 똑같이 404 다", async ({ page, qara, browser }) => {
  await openMadePrototype(page, qara, "달력");
  const missing = await page.request.get(documentUrl(page, 2));
  const stranger = await browser.newPage();
  await signUp(stranger, qara.web.url, newEmail());

  const hidden = await stranger.request.get(documentUrl(page, 1));

  expect([missing.status(), hidden.status()]).toEqual([404, 404]);
  expect(await hidden.text()).toBe(await missing.text());
  expect(await hidden.text()).toContain("프로토타입을 찾을 수 없습니다.");
  expect(hidden.headers()).toMatchObject(CAGE);
});

test("서버가 꺼져 있으면 프로토타입 문서 자리에 할 일이 보인다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await qara.server.stop();

  const answer = await page.request.get(documentUrl(page, 1));

  expect(answer.status()).toBe(503);
  expect(await answer.text()).toContain("프로토타입을 불러오지 못했습니다. 잠시 뒤 다시 열어 주세요.");
});

/** 시도마다 되면 `읽음`, 막히면 `막힘` 을 적는 프로토타입. */
const READER = `<ul></ul><script>
  const tries = {
    쿠키: () => document.cookie,
    저장소: () => localStorage.length,
    "qara 화면": () => parent.document.body.textContent,
    "qara 주소": () => parent.location.href,
  };
  for (const [name, read] of Object.entries(tries)) {
    const line = document.createElement("li");
    try { read(); line.textContent = name + " 읽음"; } catch { line.textContent = name + " 막힘"; }
    document.querySelector("ul").append(line);
  }
</script>`;

const ALL_BLOCKED = ["쿠키 막힘", "저장소 막힘", "qara 화면 막힘", "qara 주소 막힘"];

test("프로토타입 안의 스크립트가 쿠키와 qara 화면을 읽지 못한다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, READER);

  await openButton(page, 1).click();

  await expect(inside(page).getByRole("listitem")).toHaveText(ALL_BLOCKED);
});

/** 이 주소들로 네 가지 방법의 요청을 보내 보고, 잠시 뒤 `끝` 을 적는 프로토타입. 버튼을 누르면 폼도 보낸다. */
function senderTo(...targets: readonly string[]): string {
  return `<p>보내는 중</p><button onclick="sendForms()">폼 보내기</button><script>
  const add = (tag, values) => document.body.append(Object.assign(document.createElement(tag), values));
  for (const target of ${JSON.stringify(targets)}) {
    fetch(target + "/probe-fetch", { mode: "no-cors" }).catch(() => undefined);
    add("img", { src: target + "/probe-image" });
    add("script", { src: target + "/probe-script" });
    add("link", { rel: "stylesheet", href: target + "/probe-style" });
    add("form", { action: target + "/probe-form", method: "post" });
  }
  const sendForms = () => document.querySelectorAll("form").forEach((form) => form.submit());
  setTimeout(() => (document.querySelector("p").textContent = "끝"), 500);
</script>`;
}

/** 이 화면에서 나가 답까지 받은 시험 요청들. 막힌 요청은 답이 없다. */
function watchProbes(page: Page): readonly string[] {
  const answered: string[] = [];
  page.on("response", (response) => {
    if (response.url().includes("/probe-")) answered.push(response.url());
  });
  return answered;
}

test("프로토타입에서 qara 와 바깥으로 보낸 요청이 하나도 나가지 않는다", async ({ page, qara, outside }) => {
  await openMadePrototype(page, qara, senderTo(qara.web.url, outside.url));
  const answered = watchProbes(page);

  await openButton(page, 1).click();
  await expect(inside(page).getByText("끝")).toBeVisible();
  await inside(page).getByRole("button", { name: "폼 보내기" }).click();
  await page.waitForTimeout(500);

  expect(answered).toEqual([]);
  expect(outside.received).toEqual([]);
});

test("프로토타입 문서를 새 탭에서 바로 열어도 쿠키를 읽지 못하고 요청이 나가지 않는다", async ({ page, qara, outside }) => {
  await openMadePrototype(page, qara, READER + senderTo(qara.web.url, outside.url));
  const answered = watchProbes(page);

  await page.goto(documentUrl(page, 1));
  await expect(page.getByText("끝")).toBeVisible();
  await expect(page.getByRole("listitem").first()).toHaveText("쿠키 막힘");
  // 화면을 떠나려다 막힌 것이라, `click` 은 끝나지 않는 이동을 기다린다.
  await page.getByRole("button", { name: "폼 보내기" }).focus();
  await page.keyboard.press("Enter");
  await page.waitForTimeout(500);

  expect(answered).toEqual([]);
  expect(outside.received).toEqual([]);
});

/** 누르면 이 일을 하는 프로토타입. 사람이 누른 일이라 브라우저가 가장 너그럽다. */
function doing(script: string): string {
  return `<button onclick="${script}">하기</button>`;
}

test("프로토타입이 qara 화면을 다른 주소로 바꾸거나 새 창을 열지 못한다", async ({ page, qara, outside, context }) => {
  const escape = `window.open('${outside.url}/window'); top.location.href = '${outside.url}/top'`;
  await openMadePrototype(page, qara, doing(escape));
  const before = page.url();
  await openButton(page, 1).click();

  await inside(page).getByRole("button", { name: "하기" }).click();
  await page.waitForTimeout(500);

  expect(page.url()).toBe(before);
  expect(context.pages()).toHaveLength(1);
  expect(outside.received).toEqual([]);
});

test("프로토타입이 프레임을 바깥 주소로 옮기지 못한다", async ({ page, qara, outside }) => {
  await openMadePrototype(page, qara, doing(`location.href = '${outside.url}/frame'`));
  await openButton(page, 1).click();

  await inside(page).getByRole("button", { name: "하기" }).click();
  await page.waitForTimeout(500);

  expect(outside.received).toEqual([]);
});

test("로그인이 풀렸으면 프로토타입 문서 자리에 다시 로그인하라고 보인다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await page.context().clearCookies();

  const answer = await page.request.get(documentUrl(page, 1));

  expect(answer.status()).toBe(401);
  expect(await answer.text()).toContain("로그인이 풀렸습니다. 다시 로그인한 뒤 열어 주세요.");
});
