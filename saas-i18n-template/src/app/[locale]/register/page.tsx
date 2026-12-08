import Link from "next/link";
import { useTranslations } from "next-intl";
import { routing } from "@/i18n/routing";

export default function RegisterPage({
  params: { locale },
}: {
  params: { locale: string };
}) {
  const t = useTranslations("Auth");
  const activeLocale = routing.locales.includes(locale as any) ? locale : routing.defaultLocale;

  return (
    <div className="flex min-h-[70vh] items-center justify-center bg-slate-50 px-4 py-16">
      <div className="w-full max-w-md rounded-xl border border-slate-200 bg-white p-8 shadow-sm">
        <h1 className="text-2xl font-bold text-slate-900">{t("registerTitle")}</h1>
        <p className="mt-2 text-sm text-slate-600">{t("registerSubtitle")}</p>

        <form className="mt-8 space-y-4">
          <div>
            <label htmlFor="name" className="block text-sm font-medium text-slate-700">
              {t("name")}
            </label>
            <input
              id="name"
              type="text"
              required
              className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-500 focus:outline-none focus:ring-2 focus:ring-brand-500"
            />
          </div>
          <div>
            <label htmlFor="email" className="block text-sm font-medium text-slate-700">
              {t("email")}
            </label>
            <input
              id="email"
              type="email"
              required
              className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-500 focus:outline-none focus:ring-2 focus:ring-brand-500"
            />
          </div>
          <div>
            <label htmlFor="password" className="block text-sm font-medium text-slate-700">
              {t("password")}
            </label>
            <input
              id="password"
              type="password"
              required
              className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-500 focus:outline-none focus:ring-2 focus:ring-brand-500"
            />
          </div>
          <button
            type="submit"
            className="w-full rounded-lg bg-brand-600 py-2 text-sm font-medium text-white hover:bg-brand-700"
          >
            {t("registerButton")}
          </button>
        </form>

        <p className="mt-6 text-center text-sm text-slate-600">
          {t("haveAccount")}{" "}
          <Link href={`/${activeLocale}/login`} className="font-medium text-brand-600 hover:text-brand-700">
            {t("loginLink")}
          </Link>
        </p>
      </div>
    </div>
  );
}
