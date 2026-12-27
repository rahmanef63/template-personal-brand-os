import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { chromium, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { start } from "../scripts/local.mjs";

const app = await start();
const evidence = process.env.RISET_EVIDENCE;
const route = "/os/riset-kit";
const title = "Peta uji berbahan kertas";
const author = "Studio Sintetis";
let browser;
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ["--disable-background-networking", "--disable-dev-shm-usage"],
  });
  const context = await browser.newContext({
    viewport: { width: 320, height: 900 },
    hasTouch: true,
    locale: "id-ID",
    serviceWorkers: "block",
  });
  await context.route("**/*", (request) =>
    new URL(request.request().url()).origin === app.url
      ? request.continue()
      : request.abort(),
  );
  const page = await context.newPage();
  page.setDefaultTimeout(7000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  const desk = page.getByRole("region", { name: "Meja redaksi" });
  const switcher = page.locator(".switcher summary");
  async function login(code) {
    if (!(await page.getByLabel("Kode sesi lokal").isVisible())) await switcher.click();
    await page.getByLabel("Kode sesi lokal").fill(code);
    await page.getByRole("button", { name: "Masuk", exact: true }).click();
    await expect(desk).toBeVisible();
  }
  async function logout() {
    await switcher.click();
    await page.getByRole("button", { name: "Keluar", exact: true }).click();
    await expect(desk).toHaveCount(0);
  }
  const documentToggle = page.getByText("Dokumen sumber privat", {
    exact: true,
  });
  const list = page.getByRole("list", { name: "Daftar dokumen privat" });
  const addButton = page.getByRole("button", { name: "Tambahkan dokumen" });
  await page.goto(app.url + route, {waitUntil:"networkidle"});
  await expect(desk).toHaveCount(0);
  await login(app.editor);
  await expect(documentToggle).toHaveCount(0);
  await logout();
  await login(app.owner);
  await documentToggle.focus();
  await page.keyboard.press("Enter");
  await expect(list).toBeVisible();
  await expect(list.getByText(title)).toHaveCount(0);
  if (evidence) {
    await mkdir(evidence, { recursive: true });
    await documentToggle
      .locator("..")
      .screenshot({ path: join(evidence, "riset-form-320.png") });
  }

  async function fillDocument(titleValue, authorValue) {
    await page.getByLabel("Judul dokumen", { exact: true }).fill(titleValue);
    await page.getByLabel("Penulis dokumen", { exact: true }).fill(authorValue);
    await page.getByLabel("Tahun dokumen", { exact: true }).fill("2025");
    await page
      .getByLabel("Label berkas", { exact: true })
      .fill("Edisi sintetis");
    await page.getByLabel("Jumlah halaman", { exact: true }).fill("3");
  }
  await fillDocument(title, author);
  await addButton.focus();
  await page.keyboard.press("Enter");
  await expect(list.getByText(title, { exact: true })).toBeVisible();
  await expect(page.getByLabel("Judul dokumen", { exact: true })).toBeEmpty();
  await fillDocument(title.toUpperCase(), "studio  sintetis");
  await addButton.tap();
  await expect(page.getByRole("alert")).toContainText("sudah ada");
  await expect(list.getByText(title, { exact: true })).toHaveCount(1);
  await expect(page.getByLabel("Judul dokumen", { exact: true })).toHaveValue(
    title.toUpperCase(),
  );

  await page.reload({ waitUntil: "networkidle" });
  await documentToggle.click();
  await expect(list.getByText(title, { exact: true })).toBeVisible();
  await page.getByText("Catatan dan sitasi privat", { exact: true }).click();
  await page.getByLabel("Dokumen rujukan").selectOption({ label: title });
  await page.getByLabel("Judul catatan").fill("Catatan untuk Peta uji");
  await page
    .getByLabel("Isi catatan")
    .fill("Pokok bacaan dari dokumen sintetis.");
  await page.getByRole("button", { name: "Simpan entri privat" }).click();
  await expect(
    page.getByText("Catatan untuk Peta uji", { exact: true }),
  ).toBeVisible();

  for (const width of [320, 390, 768, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    assert.ok(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      String(width),
    );
  }
  if (evidence)
    await desk.screenshot({ path: join(evidence, "riset-saved-1440.png") });
  await page.setViewportSize({ width: 640, height: 900 });
  await page.addStyleTag({ content: "html { font-size: 200% }" });
  assert.ok(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
    "200% root text",
  );
  const axe = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
    .analyze();
  assert.deepEqual(
    axe.violations.map((v) => v.id),
    [],
  );
  await logout();
  await page.goto(app.url + route + "/library");
  await expect(page.getByText(title, { exact: true })).toHaveCount(0);
  await expect(documentToggle).toHaveCount(0);
  assert.equal(
    (
      await page.request.get(app.url + route + "/documents/rk-doc-atlas")
    ).status(),
    404,
  );
  assert.deepEqual(errors, []);
  console.log(
    "PASS Riset owner/guest/editor; keyboard create; touch duplicate; reload and note link; public privacy; 320/390/768/1440; 200% root text; axe.",
  );
} finally {
  await browser?.close();
  await app.stop();
}
