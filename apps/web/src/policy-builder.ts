// Interactive Compliance Policy Builder on /teams and /uk/teams.
// Uses the real hexscope.policy v1 rule kinds from the Compliance Policy Pack
// so prospective buyers can inspect what each industry profile blocks before
// buying the full pack ($29) or booking a 48-hour CI gate setup ($490).
import { openFeedback } from "./feedback";
import { currentLocale } from "./i18n";

const SHOP_URL = "https://ko-fi.com/mykytacherven/shop";

interface PolicyPreset {
  id: string;
  file: string;
  labelEn: string;
  labelUk: string;
  descEn: string;
  descUk: string;
  blockedKinds: string[];
}

interface RiskGroup {
  id: string;
  titleEn: string;
  titleUk: string;
  summaryEn: string;
  summaryUk: string;
  kinds: string[];
}

const PRESETS: PolicyPreset[] = [
  {
    id: "legal",
    file: "legal-ma.json",
    labelEn: "Legal & M&A",
    labelUk: "Юридичні фірми та M&A",
    descEn: "Client contracts, discovery bundles, and deal rooms.",
    descUk: "Клієнтські договори, матеріали справ і data rooms.",
    blockedKinds: [
      "covered", "hiddentext", "updates", "deleted", "earlier", "comments", "tracked",
      "author", "editor", "manager", "company", "label", "revisions", "history",
      "embedded", "attachments", "hiddensheets", "hiddencells", "hiddenslides", "notes",
      "links", "folder", "computer", "account", "paths", "emails", "location",
      "photoplace", "printer", "printed", "form", "custom",
    ],
  },
  {
    id: "newsroom",
    file: "newsroom-osint.json",
    labelEn: "Newsroom & OSINT",
    labelUk: "Редакції та OSINT",
    descEn: "Source protection, field photos, and leaked documents.",
    descUk: "Захист джерел, польові фото та витоки документів.",
    blockedKinds: [
      "location", "photoplace", "place", "serial", "owner", "camera", "lens", "shutter",
      "linked", "uptime", "taken", "thumbnail", "covered", "hiddentext", "updates",
      "deleted", "earlier", "author", "editor", "computer", "folder", "account", "paths",
      "downloaded", "sentfrom", "timezone", "mailer", "returnpath", "printer", "printed",
      "tags",
    ],
  },
  {
    id: "hr",
    file: "hr-recruiting.json",
    labelEn: "HR & Recruiting",
    labelUk: "HR і рекрутинг",
    descEn: "Candidate CVs, salary sheets, and internal reviews.",
    descUk: "Резюме кандидатів, таблиці зарплат і внутрішні ревʼю.",
    blockedKinds: [
      "comments", "tracked", "author", "editor", "manager", "company", "label",
      "revisions", "history", "updates", "deleted", "earlier", "covered", "hiddentext",
      "hiddensheets", "hiddencells", "notes", "emails", "folder", "computer", "account",
      "location", "custom",
    ],
  },
  {
    id: "public",
    file: "public-web-marketing.json",
    labelEn: "Public Web",
    labelUk: "Публічний веб",
    descEn: "Press kits, blog images, and downloadable assets.",
    descUk: "Прес-кіти, зображення для блогу та публічні файли.",
    blockedKinds: [
      "location", "photoplace", "serial", "owner", "author", "editor", "company",
      "computer", "folder", "account", "paths", "comments", "tracked", "prompt", "ai",
      "thumbnail", "camera", "shutter", "tags",
    ],
  },
];

const RISK_GROUPS: RiskGroup[] = [
  {
    id: "pdf-redaction",
    titleEn: "PDF redactions & hidden text",
    titleUk: "Замазування PDF і прихований текст",
    summaryEn: "Text left under black boxes, prior PDF versions, deleted objects.",
    summaryUk: "Текст під чорними прямокутниками, старі версії PDF, видалені обʼєкти.",
    kinds: ["covered", "hiddentext", "updates", "deleted", "earlier", "form"],
  },
  {
    id: "doc-history",
    titleEn: "Comments & revision history",
    titleUk: "Коментарі та історія правок",
    summaryEn: "Tracked changes, reviewer comments, speaker notes, custom tags.",
    summaryUk: "Історія правок, коментарі рецензентів, нотатки, користувацькі поля.",
    kinds: ["comments", "tracked", "revisions", "history", "notes", "custom", "label"],
  },
  {
    id: "hidden-structure",
    titleEn: "Hidden sheets, slides & embedded files",
    titleUk: "Приховані листи, слайди та вкладення",
    summaryEn: "Hidden Excel rows/sheets, hidden slides, embedded files & links.",
    summaryUk: "Приховані рядки/листи Excel, слайди, вкладені файли та посилання.",
    kinds: ["hiddensheets", "hiddencells", "hiddenslides", "embedded", "attachments", "links"],
  },
  {
    id: "location-device",
    titleEn: "GPS location & camera identifiers",
    titleUk: "GPS-координати та серійні номери камер",
    summaryEn: "Coordinates, serial numbers, shutter count, lens, thumbnails, uptime.",
    summaryUk: "Координати, серійні номери, кількість кадрів, обʼєктив, мініатюри, uptime.",
    kinds: ["location", "photoplace", "place", "serial", "owner", "camera", "lens", "shutter", "linked", "uptime", "taken", "thumbnail", "tags"],
  },
  {
    id: "author-paths",
    titleEn: "Authors, companies & local paths",
    titleUk: "Автори, компанії та локальні шляхи",
    summaryEn: "User/manager names, computer name, folder paths, printers, emails.",
    summaryUk: "Імена авторів/менеджерів, назва ПК, шляхи папок, принтери, email.",
    kinds: ["author", "editor", "manager", "company", "computer", "folder", "account", "paths", "emails", "printer", "printed", "downloaded"],
  },
  {
    id: "email-headers",
    titleEn: "Email routing headers",
    titleUk: "Службові заголовки листів",
    summaryEn: "Sender IP/server hints, timezone, mail client, return path.",
    summaryUk: "Підказки сервера/IP відправника, часовий пояс, поштовий клієнт.",
    kinds: ["sentfrom", "timezone", "mailer", "returnpath"],
  },
  {
    id: "ai-generation",
    titleEn: "AI generation prompts & tags",
    titleUk: "Промпти й мітки генерації ШІ",
    summaryEn: "Embedded prompts and AI generation markers in images.",
    summaryUk: "Вбудовані промпти та мітки ШІ-генерації у зображеннях.",
    kinds: ["prompt", "ai"],
  },
];

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text !== undefined) node.textContent = text;
  return node;
}

export function mountPolicyBuilder(container: HTMLElement): void {
  let activePreset = PRESETS[0];
  let enabledGroups = new Set<string>(
    RISK_GROUPS.filter((g) => g.kinds.some((k) => activePreset.blockedKinds.includes(k))).map((g) => g.id),
  );

  const computeBlockedKinds = (): string[] => {
    const selected = new Set<string>();
    const presetSet = new Set(activePreset.blockedKinds);
    for (const group of RISK_GROUPS) {
      if (!enabledGroups.has(group.id)) continue;
      // Start with the preset's exact rules in this group; if the user toggled on
      // an extra group that isn't in the preset, include all rules of that group.
      const fromPreset = group.kinds.filter((k) => presetSet.has(k));
      for (const k of fromPreset.length ? fromPreset : group.kinds) selected.add(k);
    }
    return [...selected];
  };

  const render = () => {
    const uk = currentLocale() === "uk";
    const blocked = computeBlockedKinds();
    const t = (en: string, ukText: string) => (uk ? ukText : en);

    const tabs = el("div", "builder-tabs");
    tabs.setAttribute("role", "tablist");
    tabs.setAttribute("aria-label", t("Industry compliance profiles", "Галузеві профілі комплаєнсу"));

    for (const preset of PRESETS) {
      const btn = el("button", "builder-tab", uk ? preset.labelUk : preset.labelEn);
      btn.type = "button";
      btn.dataset.preset = preset.id;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", String(preset.id === activePreset.id));
      btn.addEventListener("click", () => {
        activePreset = preset;
        enabledGroups = new Set(
          RISK_GROUPS.filter((g) => g.kinds.some((k) => preset.blockedKinds.includes(k))).map((g) => g.id),
        );
        render();
      });
      tabs.append(btn);
    }

    const intro = el("p", "builder-desc", uk ? activePreset.descUk : activePreset.descEn);

    const groupsWrap = el("div", "builder-groups");
    for (const group of RISK_GROUPS) {
      const label = el("label", "builder-group");
      const box = el("input");
      box.type = "checkbox";
      box.checked = enabledGroups.has(group.id);
      box.dataset.group = group.id;
      box.addEventListener("change", () => {
        if (box.checked) enabledGroups.add(group.id);
        else enabledGroups.delete(group.id);
        render();
      });
      const textWrap = el("span", "builder-group-text");
      textWrap.append(
        el("strong", undefined, uk ? group.titleUk : group.titleEn),
        el("small", undefined, uk ? group.summaryUk : group.summaryEn),
      );
      label.append(box, textWrap);
      groupsWrap.append(label);
    }

    const previewPanel = el("div", "builder-preview");
    const previewHead = el("div", "builder-preview-head");
    previewHead.append(
      el("span", "builder-file", activePreset.file),
      el(
        "span",
        "builder-count",
        t(
          `${blocked.length} blocked rule${blocked.length === 1 ? "" : "s"}`,
          `${blocked.length} правил блокування`,
        ),
      ),
    );

    const previewKinds = blocked.slice(0, 8);
    const remaining = Math.max(0, blocked.length - previewKinds.length);
    const jsonLines = [
      "{",
      '  "schema": "hexscope.policy",',
      '  "version": 1,',
      '  "require_complete": true,',
      `  "blocked_kinds": [${previewKinds.map((k) => `"${k}"`).join(", ")}${remaining ? `, /* +${remaining} more */` : ""}]`,
      "}",
    ].join("\n");

    const code = el("pre", "builder-code");
    code.append(el("code", undefined, jsonLines));

    const cli = el(
      "p",
      "builder-cli",
      `hexscope policy policies/${activePreset.file} ./outgoing/`,
    );

    const actions = el("div", "builder-actions");
    const buy = el("a", "btn btn-primary", t("Get all 4 full policies + CI ($29)", "Отримати всі 4 повні політики + CI ($29)"));
    buy.href = SHOP_URL;
    buy.target = "_blank";
    buy.rel = "noopener noreferrer";

    const setup = el("button", "btn", t("Configure this in our CI ($490)", "Налаштувати це в нашому CI ($490)"));
    setup.type = "button";
    setup.dataset.builderSetup = activePreset.id;
    setup.addEventListener("click", () => {
      const profileName = uk ? activePreset.labelUk : activePreset.labelEn;
      openFeedback({
        kind: "idea",
        prefill: `Done-For-You CI & Publication Gate Setup ($490)\n\nProfile: ${profileName} (${activePreset.file}, ${blocked.length} rules)\nTeam / company:\nWhat we need:\n`,
      });
    });
    actions.append(buy, setup);

    previewPanel.append(previewHead, code, cli, actions);
    container.replaceChildren(tabs, intro, groupsWrap, previewPanel);
  };

  render();
  window.addEventListener("hexscope:locale", render);
}
