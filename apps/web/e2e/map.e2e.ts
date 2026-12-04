import { expect, test } from "@playwright/test";

interface Snapshot {
  speed: number;
  remainingMeters: number;
  cost: number;
  x: number;
  y: number;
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
  expect((await snapshot(page)).mode).toBe("walk");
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
