CREATE TABLE public."links" (
  "tenant_id" text NOT NULL DEFAULT current_setting('app.tenant'),
  "id" uuid NOT NULL,
  "tuner" character varying(250) NOT NULL,
  "code" character varying(64) NOT NULL,
  "made_at" timestamp with time zone NOT NULL,
  "created_time" timestamp with time zone NOT NULL DEFAULT now(),
  "updated_time" timestamp with time zone NOT NULL DEFAULT now(),
  "version" bigint NOT NULL DEFAULT 1,
  "authz_token" text NOT NULL DEFAULT '',
  CONSTRAINT "links_pkey" PRIMARY KEY ("tenant_id", "id"),
  CONSTRAINT "links_tuner_check" CHECK (char_length("tuner") >= 3),
  CONSTRAINT "links_code_check" CHECK (char_length("code") >= 32)
);
CREATE INDEX "links_tuner_search" ON public."links" ("tenant_id" COLLATE pg_catalog."C", "tuner" COLLATE pg_catalog."C");
CREATE INDEX "links_code_search" ON public."links" ("tenant_id" COLLATE pg_catalog."C", "code" COLLATE pg_catalog."C");
CREATE TABLE public."letters" (
  "tenant_id" text NOT NULL DEFAULT current_setting('app.tenant'),
  "id" uuid NOT NULL,
  "link_id" uuid NOT NULL,
  "key" character varying(120) NOT NULL,
  "body" character varying(900000) NOT NULL,
  "received_at" timestamp with time zone NOT NULL,
  "created_time" timestamp with time zone NOT NULL DEFAULT now(),
  "updated_time" timestamp with time zone NOT NULL DEFAULT now(),
  "version" bigint NOT NULL DEFAULT 1,
  "authz_token" text NOT NULL DEFAULT '',
  CONSTRAINT "letters_pkey" PRIMARY KEY ("tenant_id", "id"),
  CONSTRAINT "letters_key_check" CHECK (char_length("key") >= 1),
  CONSTRAINT "letters_link_id_fkey" FOREIGN KEY ("tenant_id", "link_id") REFERENCES public."links" ("tenant_id", "id")
);
CREATE INDEX "letters_link_id_search" ON public."letters" ("tenant_id" COLLATE pg_catalog."C", "link_id");
CREATE INDEX "letters_key_search" ON public."letters" ("tenant_id" COLLATE pg_catalog."C", "key" COLLATE pg_catalog."C");
CREATE UNIQUE INDEX "letters_link_id_key_key" ON public."letters" ("tenant_id" COLLATE pg_catalog."C", "link_id", "key" COLLATE pg_catalog."C");
CREATE TABLE public."pages" (
  "tenant_id" text NOT NULL DEFAULT current_setting('app.tenant'),
  "id" uuid NOT NULL,
  "link_id" uuid NOT NULL,
  "key" character varying(120) NOT NULL,
  "rev" character varying(40) NOT NULL,
  "body" character varying(900000) NOT NULL,
  "created_time" timestamp with time zone NOT NULL DEFAULT now(),
  "updated_time" timestamp with time zone NOT NULL DEFAULT now(),
  "version" bigint NOT NULL DEFAULT 1,
  "authz_token" text NOT NULL DEFAULT '',
  CONSTRAINT "pages_pkey" PRIMARY KEY ("tenant_id", "id"),
  CONSTRAINT "pages_key_check" CHECK (char_length("key") >= 1),
  CONSTRAINT "pages_rev_check" CHECK (char_length("rev") >= 1),
  CONSTRAINT "pages_link_id_fkey" FOREIGN KEY ("tenant_id", "link_id") REFERENCES public."links" ("tenant_id", "id")
);
CREATE INDEX "pages_link_id_search" ON public."pages" ("tenant_id" COLLATE pg_catalog."C", "link_id");
CREATE INDEX "pages_key_search" ON public."pages" ("tenant_id" COLLATE pg_catalog."C", "key" COLLATE pg_catalog."C");
CREATE INDEX "pages_rev_search" ON public."pages" ("tenant_id" COLLATE pg_catalog."C", "rev" COLLATE pg_catalog."C");
CREATE UNIQUE INDEX "pages_link_id_key_key" ON public."pages" ("tenant_id" COLLATE pg_catalog."C", "link_id", "key" COLLATE pg_catalog."C");
