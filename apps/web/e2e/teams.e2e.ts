// Teams & Compliance monetization page (/teams and /uk/teams): pricing tiers,
// Ko-fi Shop link, EN/UK language switching, and prefilled B2B feedback dialog.
import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    if (!localStorage.getItem("hexscope.language")) localStorage.setItem("hexscope.language", "en");
    localStorage.setItem("hexscope.tour", "done");
  });
});

test("teams page shows 3 pricing tiers, Ko-fi Shop link, and switches EN/UK", async ({ page }) => {
  await page.goto("./teams");
  await expect(page).toHaveTitle("Teams & Compliance — hexscope");
  await expect(page.locator("h1")).toHaveText("Keep sensitive metadata out of every file your team sends");

  // Three distinct paid tiers.
  const tiers = page.locator(".tier-card");
  await expect(tiers).toHaveCount(3);
  await expect(tiers.nth(0)).toContainText("Compliance Policy Pack");
  await expect(tiers.nth(0).locator(".tier-price strong")).toHaveText("$29");
  await expect(tiers.nth(1)).toContainText("Team License & Invoice");
  await expect(tiers.nth(1).locator(".tier-price strong")).toHaveText("$149");
  await expect(tiers.nth(2)).toContainText("Done-For-You CI & Gate Setup");
  await expect(tiers.nth(2).locator(".tier-price strong")).toHaveText("$490");

  // Direct checkout link points to Ko-fi Shop safely in a new tab.
  const shopLink = tiers.nth(0).locator('a[href="https://ko-fi.com/mykytacherven/shop"]');
  await expect(shopLink).toBeVisible();
  await expect(shopLink).toHaveAttribute("target", "_blank");
  await expect(shopLink).toHaveAttribute("rel", "noopener noreferrer");

  // Footer links to Support without duplicating the Teams link.
  await expect(page.locator('.story-reach a[href="support"]')).toBeVisible();
  await expect(page.locator('.story-reach a[href="teams"]')).toHaveCount(0);

  // Switch EN -> UK.
  await page.getByRole("button", { name: "Перемкнути мову на українську" }).click();
  await expect(page).toHaveURL(/\/uk\/teams$/);
  await expect(page).toHaveTitle("Команди й комплаєнс — hexscope");
  await expect(page.locator("h1")).toHaveText("Приберіть чутливі метадані з кожного файла, який надсилає ваша команда");
  await expect(page.locator(".tier-card")).toHaveCount(3);
  await expect(page.locator(".tier-card").nth(0)).toContainText("Пакет політик комплаєнсу");
  await expect(page.locator(".tier-card").nth(1)).toContainText("Командна ліцензія та рахунок");
  await expect(page.locator(".tier-card").nth(2)).toContainText("Налаштування CI-гейту під ключ");

  // Switch UK -> EN.
  await page.getByRole("button", { name: "Switch language to English" }).click();
  await expect(page).toHaveURL(/\/teams$/);
  await expect(page.locator("h1")).toHaveText("Keep sensitive metadata out of every file your team sends");
});

test("teams CTAs open the feedback dialog with topic prefilled and submit cleanly", async ({ page }) => {
  const got: { sent: Record<string, string> | null } = { sent: null };
  await page.route("**/api/feedback", async (route) => {
    got.sent = route.request().postDataJSON();
    await route.fulfill({ status: 204 });
  });

  await page.goto("./teams");
  const invoiceBtn = page.locator('[data-feedback-teams]').nth(0);
  const setupBtn = page.locator('[data-feedback-teams]').nth(1);

  // Invoice request prefill ($149/year).
  await invoiceBtn.click();
  const dialog = page.locator("dialog.feedback");
  await expect(dialog).toBeVisible();
  const message = dialog.getByRole("textbox", { name: "Your message" });
  await expect(message).toHaveValue(/Team License \(\$149\/year\)/);
  await expect(message).toHaveValue(/Team \/ company:/);
  await expect(message).toHaveValue(/What we need:/);
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toHaveCount(0);

  // Done-For-You setup prefill ($490) and submission.
  await setupBtn.click();
  await expect(dialog).toBeVisible();
  await expect(message).toHaveValue(/Done-For-You CI & Publication Gate Setup \(\$490\)/);
  await message.fill("Done-For-You CI & Publication Gate Setup ($490)\n\nTeam / company: Acme Legal\nWhat we need: GitHub Actions PDF gate");
  await dialog.getByRole("button", { name: "Send" }).click();
  await expect(dialog).toContainText("Sent. Thank you — it will be read.");
  expect(got.sent).toMatchObject({
    kind: "idea",
    page: "/teams",
    lang: "en",
    website: "",
  });
  expect(got.sent?.message).toContain("Acme Legal");
});

test("Ukrainian teams page opens feedback dialog with prefill", async ({ page }) => {
  await page.goto("./uk/teams");
  await page.locator('[data-feedback-teams]').first().click();
  const dialog = page.locator("dialog.feedback");
  await expect(dialog).toBeVisible();
  await expect(dialog.locator("textarea.feedback-message")).toHaveValue(/Team License \(\$149\/year\)/);
});
