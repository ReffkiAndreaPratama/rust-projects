"use client";

import { useLocale, useTranslations } from "next-intl";
import { routing } from "@/i18n/routing";

export function LocaleSwitcher() {
  const t = useTranslations("LanguageSwitcher");
  const locale = useLocale();

  const locales = routing.locales;

  return (
    <label className="sr-only">{t("label")}</label>
    <select
      aria-label={t("label")}
      className="rounded-md border border-slate-300 px-2 py-1 text-sm text-slate-700"
      value={locale}
      onChange={(e) => {
        const next = e.target.value;
        window.location.href = `/${next}`;
      }}
    >
      {locales.map((l) => (
        <option key={l} value={l}>
          {l.toUpperCase()}
        </option>
      ))}
    </select>
  );
}
