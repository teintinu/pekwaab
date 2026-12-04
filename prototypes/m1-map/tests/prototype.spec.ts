import { expect, test } from "@playwright/test";

interface Snapshot {
  position: { lng: number; lat: number };
  screen: { x: number; y: number };
  follow: boolean;
  paused: boolean;
  mode: string;
  ready: boolean;
}

async function snapshot(page: import("@playwright/test").Page): Promise<Snapshot> {
  return page.evaluate(() => (window as unknown as { __pekwaabProto: Snapshot }).__pekwaabProto);
}

test("renders the map, the vehicle and the readout", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("#map")).toBeVisible();
  await expect(page.locator("#vehicle")).toBeVisible();
  await expect(page.locator("#speed")).not.toHaveText("0");
  await expect(page.locator("#mode-label")).toHaveText("Driving");
  await expect(page.locator("#heading")).not.toHaveText("");
  await expect.poll(async () => (await snapshot(page)).ready, { timeout: 10_000 }).toBe(true);
});

test("switching to walk updates the readout", async ({ page }) => {
  await page.goto("/");
  await page.selectOption("#mode", "walk");
  await expect(page.locator("#mode-label")).toHaveText("Walking");
  await expect(page.locator("#speed")).toHaveText("5");
  expect((await snapshot(page)).mode).toBe("walk");
});

test("pause keeps the vehicle still", async ({ page }) => {
  await page.goto("/");
  await page.waitForTimeout(400);
  await page.click("#pause");
  await expect(page.locator("#pause")).toHaveText("Resume");
  const first = await snapshot(page);
  await page.waitForTimeout(500);
  const second = await snapshot(page);
  expect(second.position).toEqual(first.position);
  expect(second.paused).toBe(true);
});

test("follow and night toggles flip state", async ({ page }) => {
  await page.goto("/");
  const follow = page.locator("#follow");
  await expect(follow).toHaveAttribute("aria-pressed", "true");
  await follow.click();
  await expect(follow).toHaveAttribute("aria-pressed", "false");
  expect((await snapshot(page)).follow).toBe(false);

  const night = page.locator("#night");
  await night.click();
  await expect(night).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("body")).toHaveClass(/night/);
});

test("the vehicle stays near the bottom center while following", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => (window as unknown as { __pekwaabProto: Snapshot }).__pekwaabProto.ready === true,
  );
  await page.waitForTimeout(800);
  const { screen } = await snapshot(page);
  const viewport = page.viewportSize()!;
  expect(Math.abs(screen.x - viewport.width / 2)).toBeLessThan(viewport.width * 0.2);
  expect(screen.y).toBeGreaterThan(viewport.height * 0.5);
  expect(screen.y).toBeLessThan(viewport.height * 0.92);
});

test("shows the fuel cost of the remaining trip", async ({ page }) => {
  await page.goto("/");
  const cost = page.locator("#cost");
  await expect(cost).toContainText("€");
  await expect(cost).not.toHaveText("€ 0.00");
});
