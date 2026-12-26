ALTER TABLE public."libraries" ENABLE ROW LEVEL SECURITY;
ALTER TABLE public."libraries" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS stego_tenant ON public."libraries";
CREATE POLICY stego_tenant ON public."libraries" USING ("tenant_id" = pg_catalog.current_setting('app.tenant', true)) WITH CHECK ("tenant_id" = pg_catalog.current_setting('app.tenant', true));
ALTER TABLE public."changes" ENABLE ROW LEVEL SECURITY;
ALTER TABLE public."changes" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS stego_tenant ON public."changes";
CREATE POLICY stego_tenant ON public."changes" USING ("tenant_id" = pg_catalog.current_setting('app.tenant', true)) WITH CHECK ("tenant_id" = pg_catalog.current_setting('app.tenant', true));
