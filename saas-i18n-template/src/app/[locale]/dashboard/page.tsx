import Link from "next/link";
import { useTranslations } from "next-intl";
import { routing } from "@/i18n/routing";

export default function DashboardPage({
  params: { locale },
}: {
  params: { locale: string };
}) {
  const t = useTranslations("Dashboard");
  const activeLocale = routing.locales.includes(locale as any) ? locale : routing.defaultLocale;

  return (
    <div className="min-h-screen bg-slate-50">
      <aside className="fixed inset-y-0 left-0 z-40 hidden w-64 border-r border-slate-200 bg-white md:block">
        <div className="flex h-16 items-center px-6 text-lg font-bold text-slate-900">
          {t("title")}
        </div>
        <nav className="mt-6 space-y-1 px-4">
          <Link
            href={`/${activeLocale}/dashboard`}
            className="block rounded-lg px-3 py-2 text-sm font-medium text-brand-600"
          >
            {t("sidebar.overview")}
          </Link>
          <Link
            href={`/${activeLocale}/dashboard`}
            className="block rounded-lg px-3 py-2 text-sm text-slate-700 hover:bg-slate-100"
          >
            {t("sidebar.projects")}
          </Link>
          <Link
            href={`/${activeLocale}/dashboard`}
            className="block rounded-lg px-3 py-2 text-sm text-slate-700 hover:bg-slate-100"
          >
            {t("sidebar.customers")}
          </Link>
          <Link
            href={`/${activeLocale}/dashboard`}
            className="block rounded-lg px-3 py-2 text-sm text-slate-700 hover:bg-slate-100"
          >
            {t("sidebar.settings")}
          </Link>
          <Link
            href={`/${activeLocale}`}
            className="block rounded-lg px-3 py-2 text-sm text-slate-700 hover:bg-slate-100 mt-4"
          >
            {t("sidebar.backToHome")}
          </Link>
        </nav>
      </aside>

      <main className="ml-0 md:ml-64 p-8">
        <h1 className="text-2xl font-bold text-slate-900">{t("title")}</h1>
        <p className="mt-1 text-sm text-slate-600">{t("welcome")}</p>

        <div className="mt-8 grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
          {[
            { key: "revenue", label: t("stats.revenue"), value: "$1,234" },
            { key: "users", label: t("stats.users"), value: "842" },
            { key: "conversion", label: t("stats.conversion"), value: "4.2%" },
            { key: "growth", label: t("stats.growth"), value: "12%" },
          ].map(({ key, label, value }) => (
            <div key={key} className="rounded-xl border border-slate-200 bg-white p-6">
              <p className="text-sm text-slate-500">{label}</p>
              <p className="mt-2 text-2xl font-bold text-slate-900">{value}</p>
            </div>
          ))}
        </div>

        <div className="mt-8">
          <h2 className="text-lg font-semibold text-slate-900">{t("recentActivity")}</h2>
          <p className="mt-2 text-sm text-slate-500">{t("activityEmpty")}</p>
        </div>
      </main>
    </div>
  );
}
