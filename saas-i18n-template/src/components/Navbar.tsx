import Link from "next/link";
import { useTranslations } from "next-intl";
import { routing } from "@/i18n/routing";
import { LocaleSwitcher } from "./LocaleSwitcher";

export function Navbar() {
  const t = useTranslations("Nav");

  return (
    <header className="sticky top-0 z-50 w-full border-b border-slate-200 bg-white/80 backdrop-blur">
      <nav className="mx-auto flex h-16 max-w-6xl items-center justify-between px-4">
        <Link href={`/${routing.defaultLocale}`} className="text-lg font-bold text-slate-900">
          {t("Nav.brand")}
        </Link>

        <div className="hidden items-center gap-8 md:flex">
          <Link href={`/${routing.defaultLocale}/#features`} className="text-sm text-slate-600 hover:text-slate-900">
            {t("Nav.features")}
          </Link>
          <Link href={`/${routing.defaultLocale}/pricing`} className="text-sm text-slate-600 hover:text-slate-900">
            {t("Nav.pricing")}
          </Link>
        </div>

        <div className="flex items-center gap-3">
          <LocaleSwitcher />
          <Link
            href={`/${routing.defaultLocale}/login`}
            className="hidden rounded-lg px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-100 sm:block"
          >
            {t("Nav.login")}
          </Link>
          <Link
            href={`/${routing.defaultLocale}/register`}
            className="rounded-lg bg-brand-600 px-4 py-2 text-sm font-medium text-white hover:bg-brand-700"
          >
            {t("Nav.register")}
          </Link>
        </div>
      </nav>
    </header>
  );
}
