CREATE TABLE public."libraries" (
  "tenant_id" text NOT NULL DEFAULT current_setting('app.tenant'),
  "id" uuid NOT NULL,
  "name" character varying(40) NOT NULL,
  "created_time" timestamp with time zone NOT NULL DEFAULT now(),
  "updated_time" timestamp with time zone NOT NULL DEFAULT now(),
  "version" bigint NOT NULL DEFAULT 1,
  "authz_token" text NOT NULL DEFAULT '',
  CONSTRAINT "libraries_pkey" PRIMARY KEY ("tenant_id", "id"),
  CONSTRAINT "libraries_name_check" CHECK (char_length("name") >= 1)
);
CREATE INDEX "libraries_name_search" ON public."libraries" ("tenant_id" COLLATE pg_catalog."C", "name" COLLATE pg_catalog."C");
CREATE UNIQUE INDEX "libraries_name_key" ON public."libraries" ("tenant_id" COLLATE pg_catalog."C", "name" COLLATE pg_catalog."C");
CREATE TABLE public."changes" (
  "tenant_id" text NOT NULL DEFAULT current_setting('app.tenant'),
  "id" uuid NOT NULL,
  "library_id" uuid NOT NULL,
  "change_id" character varying(64) NOT NULL,
  "record" character varying(120) NOT NULL,
  "deleted" boolean NOT NULL DEFAULT false,
  "changed_at" timestamp with time zone NOT NULL,
  "body" character varying(900000),
  "received_at" timestamp with time zone NOT NULL,
  "created_time" timestamp with time zone NOT NULL DEFAULT now(),
  "updated_time" timestamp with time zone NOT NULL DEFAULT now(),
  "version" bigint NOT NULL DEFAULT 1,
  "authz_token" text NOT NULL DEFAULT '',
  CONSTRAINT "changes_pkey" PRIMARY KEY ("tenant_id", "id"),
  CONSTRAINT "changes_change_id_check" CHECK (char_length("change_id") >= 16),
  CONSTRAINT "changes_record_check" CHECK (char_length("record") >= 1),
  CONSTRAINT "changes_library_id_fkey" FOREIGN KEY ("tenant_id", "library_id") REFERENCES public."libraries" ("tenant_id", "id")
);
CREATE INDEX "changes_library_id_search" ON public."changes" ("tenant_id" COLLATE pg_catalog."C", "library_id");
CREATE INDEX "changes_change_id_search" ON public."changes" ("tenant_id" COLLATE pg_catalog."C", "change_id" COLLATE pg_catalog."C");
CREATE INDEX "changes_record_search" ON public."changes" ("tenant_id" COLLATE pg_catalog."C", "record" COLLATE pg_catalog."C");
CREATE INDEX "changes_deleted_search" ON public."changes" ("tenant_id" COLLATE pg_catalog."C", "deleted");
CREATE UNIQUE INDEX "changes_library_id_change_id_key" ON public."changes" ("tenant_id" COLLATE pg_catalog."C", "library_id", "change_id" COLLATE pg_catalog."C");
