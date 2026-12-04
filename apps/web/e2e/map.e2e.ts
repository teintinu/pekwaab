import { expect, test } from "@playwright/test";

interface Snapshot {
  speed: number;
  remainingMeters: number;
  cost: number;
  x: number;
  y: number;
  aheadX: number;
  aheadY: number;
  ready: boolean;
  paused: boolean;
  follow: boolean;
  mode: string;
}

async function snapshot(page: import("@playwright/test").Page): Promise<Snapshot> {
  return page.evaluate(() => (window as unknown as { __pekwaab: Snapshot }).__pekwaab);
}

test("renders the map, the vehicle and the live readout", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => (window as unknown as { __pekwaab?: Snapshot }).__pekwaab?.ready === true,
  );
  await expect(page.getByTestId("map")).toBeVisible();
  await expect(page.getByTestId("vehicle")).toBeVisible();
  await expect(page.getByTestId("speed")).toHaveText("52");
  await expect(page.getByTestId("cost")).toContainText("€");
});

test("walk mode updates the speed", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("mode").selectOption("walk");
  await expect(page.getByTestId("speed")).toHaveText("5");
  await page.waitForFunction(
    () => (window as unknown as { __pekwaab?: Snapshot }).__pekwaab?.mode === "walk",
  );
});

test("pause keeps the vehicle still", async ({ page }) => {
  await page.goto("/");
  await page.waitForTimeout(400);
  await page.getByRole("button", { name: "Pause" }).click();
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible();
  const first = await snapshot(page);
  await page.waitForTimeout(500);
  const second = await snapshot(page);
  expect(second.x).toBe(first.x);
  expect(second.y).toBe(first.y);
});

test("follow and night toggles flip state", async ({ page }) => {
  await page.goto("/");
  const follow = page.getByRole("button", { name: "Follow" });
  await expect(follow).toHaveAttribute("aria-pressed", "true");
  await follow.click();
  await expect(follow).toHaveAttribute("aria-pressed", "false");
  await page.waitForFunction(
    () => (window as unknown as { __pekwaab?: Snapshot }).__pekwaab?.follow === false,
  );

  const night = page.getByRole("button", { name: "Night" });
  await night.click();
  await expect(night).toHaveAttribute("aria-pressed", "true");
});

test("the vehicle stays near the bottom center while following", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => (window as unknown as { __pekwaab?: Snapshot }).__pekwaab?.ready === true,
  );
  await page.waitForTimeout(800);
  const { x, y } = await snapshot(page);
  expect(Math.abs(x - 195)).toBeLessThan(70);
  expect(y).toBeGreaterThan(390);
});

test("sound menu opens, lets you choose and closes", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Sound" }).click();
  const menu = page.getByTestId("sound-menu");
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("menuitemradio")).toHaveCount(3);
  await menu.getByRole("menuitemradio", { name: "Mute" }).click();
  await expect(menu).toHaveCount(0);
});

test("sound menu closes by itself after 1.5s", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Sound" }).click();
  await expect(page.getByTestId("sound-menu")).toBeVisible();
  await page.waitForTimeout(1_700);
  await expect(page.getByTestId("sound-menu")).toHaveCount(0);
});

test("clicking the sound button again closes the menu", async ({ page }) => {
  await page.goto("/");
  const button = page.getByRole("button", { name: "Sound" });
  await button.click();
  await expect(page.getByTestId("sound-menu")).toBeVisible();
  await button.click();
  await expect(page.getByTestId("sound-menu")).toHaveCount(0);
});

test("the button border shows the auto-close progress", async ({ page }) => {
  await page.goto("/");
  const button = page.getByRole("button", { name: "Sound" });
  await button.click();
  await page.waitForTimeout(700);
  const progress = Number(await button.getAttribute("data-progress"));
  expect(progress).toBeGreaterThan(0.2);
  expect(progress).toBeLessThanOrEqual(1);
});

test("the road ahead points to the top and the vehicle stays low", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => (window as unknown as { __pekwaab?: Snapshot }).__pekwaab?.ready === true,
  );
  await page.waitForTimeout(800);
  const view = await snapshot(page);
  const viewport = page.viewportSize()!;
  expect(Math.abs(view.aheadX - view.x)).toBeLessThan(30);
  expect(view.aheadY).toBeLessThan(view.y);
  expect(view.y).toBeGreaterThan(viewport.height * 0.6);
  expect(view.y).toBeLessThan(viewport.height * 0.95);
});
