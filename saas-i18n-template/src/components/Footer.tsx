import Link from "next/link";
import { useTranslations } from "next-intl";
import { routing } from "@/i18n/routing";

export function Footer() {
  const t = useTranslations("Footer");

  return (
    <footer className="border-t border-slate-200 bg-white">
      <div className="mx-auto max-w-6xl px-4 py-10">
        <div className="flex flex-col items-center justify-between gap-6 md:flex-row">
          <div>
            <p className="text-lg font-bold text-slate-900">{t("tagline")}</p>
            <p className="mt-1 text-sm text-slate-500">{t("rights")}</p>
          </div>

          <div className="flex gap-12">
            <div className="space-y-2">
              <p className="text-sm font-semibold text-slate-900">{t("product")}</p>
              <Link href={`/${routing.defaultLocale}/#features`} className="block text-sm text-slate-500 hover:text-slate-900">
                {t("product")}
              </Link>
              <Link href={`/${routing.defaultLocale}/pricing`} className="block text-sm text-slate-500 hover:text-slate-900">
                {t("pricing")}
              </Link>
            </div>
            <div className="space-y-2">
              <p className="text-sm font-semibold text-slate-900">{t("company")}</p>
              <a href="#" className="block text-sm text-slate-500 hover:text-slate-900">{t("about")}</a>
              <a href="#" className="block text-sm text-slate-500 hover:text-slate-900">{t("careers")}</a>
            </div>
            <div className="space-y-2">
              <p className="text-sm font-semibold text-slate-900">{t("legal")}</p>
              <a href="#" className="block text-sm text-slate-500 hover:text-slate-900">{t("privacy")}</a>
              <a href="#" className="block text-sm text-slate-500 hover:text-slate-900">{t("terms")}</a>
            </div>
          </div>
        </div>
      </div>
    </footer>
  );
}
