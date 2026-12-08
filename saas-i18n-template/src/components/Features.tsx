import { useTranslations } from "next-intl";
import Link from "next/link";
import { routing } from "@/i18n/routing";

export function Features() {
  const t = useTranslations("Features");

  const items = [
    "fast",
    "i18n",
    "auth",
    "dashboard",
    "pricing",
    "stack",
  ] as const;

  return (
    <section id="features" className="bg-white py-20">
      <div className="mx-auto max-w-6xl px-4">
        <p className="text-center text-sm font-semibold uppercase tracking-wide text-brand-600">
          {t("eyebrow")}
        </p>
        <h2 className="mt-2 text-center text-3xl font-bold text-slate-900 md:text-4xl">
          {t("title")}
        </h2>
        <p className="mx-auto mt-4 max-w-2xl text-center text-slate-600">{t("subtitle")}</p>

        <div className="mt-12 grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
          {items.map((key) => (
            <div key={key} className="rounded-xl border border-slate-200 p-6">
              <h3 className="text-base font-semibold text-slate-900">
                {t(`items.${key}.title` as any)}
              </h3>
              <p className="mt-2 text-sm text-slate-600">
                {t(`items.${key}.description` as any)}
              </p>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

export function PricingSection() {
  const t = useTranslations("Pricing");
  const locale = routing.defaultLocale;

  const plans = ["starter", "pro", "business"] as const;

  return (
    <section id="pricing" className="bg-slate-50 py-20">
      <div className="mx-auto max-w-6xl px-4">
        <p className="text-center text-sm font-semibold uppercase tracking-wide text-brand-600">
          {t("eyebrow")}
        </p>
        <h2 className="mt-2 text-center text-3xl font-bold text-slate-900 md:text-4xl">
          {t("title")}
        </h2>
        <p className="mx-auto mt-4 max-w-2xl text-center text-slate-600">{t("subtitle")}</p>

        <div className="mt-12 grid gap-6 lg:grid-cols-3">
          {plans.map((key) => (
            <div
              key={key}
              className={`relative rounded-xl border bg-white p-8 ${
                key === "pro" ? "border-brand-600 shadow-lg" : "border-slate-200"
              }`}
            >
              {key === "pro" && (
                <span className="absolute -top-3 left-1/2 -translate-x-1/2 rounded-full bg-brand-600 px-3 py-1 text-xs font-semibold text-white">
                  {t("popular")}
                </span>
              )}
              <h3 className="text-lg font-semibold text-slate-900">
                {t(`plans.${key}.name` as any)}
              </h3>
              <p className="mt-1 text-sm text-slate-600">
                {t(`plans.${key}.description` as any)}
              </p>
              <p className="mt-6">
                <span className="text-4xl font-bold text-slate-900">
                  {t(`plans.${key}.price` as any)}
                </span>
                <span className="ml-1 text-sm text-slate-500">{t("perMonth")}</span>
              </p>
              <ul className="mt-6 space-y-3">
                {(
                  t(`plans.${key}.features` as any) as string[]
                ).map((feature) => (
                  <li key={feature} className="flex items-center gap-2 text-sm text-slate-700">
                    <span className="text-green-600">✓</span> {feature}
                  </li>
                ))}
              </ul>
              <Link
                href={`/${locale}/register`}
                className={`mt-8 block rounded-lg py-3 text-center text-sm font-medium ${
                  key === "pro"
                    ? "bg-brand-600 text-white hover:bg-brand-700"
                    : "border border-slate-300 text-slate-700 hover:bg-slate-50"
                }`}
              >
                {t("cta")}
              </Link>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
