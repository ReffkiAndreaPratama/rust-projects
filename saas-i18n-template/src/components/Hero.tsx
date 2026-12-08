import Link from "next/link";
import { useTranslations } from "next-intl";
import { routing } from "@/i18n/routing";

export function Hero() {
  const t = useTranslations("Hero");
  const locale = routing.defaultLocale;

  return (
    <section className="relative overflow-hidden bg-gradient-to-b from-brand-50 to-white">
      <div className="mx-auto max-w-6xl px-4 pb-20 pt-20 text-center">
        <span className="inline-flex items-center rounded-full bg-brand-100 px-3 py-1 text-xs font-medium text-brand-700">
          {t("badge")}
        </span>

        <h1 className="mx-auto mt-6 max-w-3xl text-4xl font-bold tracking-tight text-slate-900 md:text-6xl">
          {t("title")}
        </h1>

        <p className="mx-auto mt-6 max-w-2xl text-lg text-slate-600">{t("subtitle")}</p>

        <div className="mt-10 flex flex-col items-center justify-center gap-4 sm:flex-row">
          <Link
            href={`/${locale}/register`}
            className="rounded-lg bg-brand-600 px-6 py-3 text-base font-medium text-white hover:bg-brand-700"
          >
            {t("ctaPrimary")}
          </Link>
          <Link
            href={`/${locale}/pricing`}
            className="rounded-lg border border-slate-300 px-6 py-3 text-base font-medium text-slate-700 hover:bg-slate-50"
          >
            {t("ctaSecondary")}
          </Link>
        </div>

        <p className="mt-4 text-sm text-slate-500">{t("note")}</p>
      </div>
    </section>
  );
}
