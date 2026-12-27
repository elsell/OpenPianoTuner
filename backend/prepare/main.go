// Prepare makes ready what the service needs and Stego leaves to whoever runs it. It is safe to run again at every start.
//
//	prepare database   the roles, their passwords and the two databases, as PostgreSQL's administrator
//	prepare wait       nothing, until SpiceDB answers, which it does once its database is there
//	prepare operator <id>   the grant in SpiceDB that lets a person open and end tenants, after the service's migrate
//	prepare everyone <tenant>   for a service with one tenant for all: opens it, and lets everyone who can sign in take part
//
// It does so for the service named in SERVICE, or for opentuner.
//
// The administrator's connection comes from the PG variables that every PostgreSQL tool reads. The passwords are the ones in the
// addresses that the service and SpiceDB themselves use, so each is written down once.
package main

import (
	"context"
	"crypto/sha256"
	"encoding/base64"
	"errors"
	"fmt"
	"log"
	"net/url"
	"os"
	"strings"
	"time"

	v1 "github.com/authzed/authzed-go/proto/authzed/api/v1"
	"github.com/jackc/pgx/v5"
	"google.golang.org/grpc"
	"google.golang.org/grpc/credentials"
	"google.golang.org/grpc/credentials/insecure"
	healthpb "google.golang.org/grpc/health/grpc_health_v1"
	"google.golang.org/grpc/metadata"
)

func main() {
	log.SetFlags(0)
	ctx, done := context.WithTimeout(context.Background(), 5*time.Minute)
	defer done()
	steps := map[string]func(context.Context) error{"database": database, "wait": wait}
	step := steps[strings.Join(os.Args[1:], " ")]
	if len(os.Args) == 3 {
		about := map[string]func(context.Context, string) error{"operator": operator, "everyone": everyone}[os.Args[1]]
		if about != nil {
			step = func(ctx context.Context) error { return about(ctx, os.Args[2]) }
		}
	}
	if step == nil {
		log.Fatal("usage: prepare database | wait | operator <id> | everyone <tenant>")
	}
	// What it leans on may still be starting.
	for {
		err := step(ctx)
		if err == nil {
			return
		}
		log.Print(err)
		select {
		case <-ctx.Done():
			os.Exit(1)
		case <-time.After(3 * time.Second):
		}
	}
}

func database(ctx context.Context) error {
	admin, err := pgx.Connect(ctx, "")
	if err != nil {
		return err
	}
	defer admin.Close(ctx)

	spicedb, err := login("SPICEDB_DATABASE_URL")
	if err != nil {
		return err
	}
	if err := role(ctx, admin, spicedb); err != nil {
		return err
	}
	if err := create(ctx, admin, spicedb.database, spicedb.name); err != nil {
		return err
	}

	var service []account
	for _, name := range []string{"STEGO_MIGRATION_DATABASE_URL", "DATABASE_URL", "STEGO_WORKER_DATABASE_URL", "STEGO_RELAY_DATABASE_URL"} {
		one, err := login(name)
		if err != nil {
			return err
		}
		service = append(service, one)
	}
	if err := create(ctx, admin, service[0].database, ""); err != nil {
		return err
	}
	if err := roles(ctx, admin.Config().Copy(), service[0]); err != nil {
		return err
	}
	for _, one := range service {
		if err := role(ctx, admin, one); err != nil {
			return err
		}
	}
	log.Print("The databases and their roles are ready.")
	return nil
}

type account struct{ name, password, database string }

func login(variable string) (account, error) {
	address, err := url.Parse(os.Getenv(variable))
	if err != nil || address.User == nil {
		return account{}, errors.New(variable + " has to be an address like postgres://name:password@host/database")
	}
	password, _ := address.User.Password()
	one := account{address.User.Username(), password, strings.TrimPrefix(address.Path, "/")}
	if one.name == "" || one.password == "" || one.database == "" {
		return account{}, errors.New(variable + " has to name a role, its password and a database")
	}
	return one, nil
}

func role(ctx context.Context, admin *pgx.Conn, one account) error {
	var there bool
	if err := admin.QueryRow(ctx, "SELECT EXISTS (SELECT FROM pg_roles WHERE rolname = $1)", one.name).Scan(&there); err != nil {
		return err
	}
	do := "ALTER"
	if !there {
		do = "CREATE"
	}
	return run(ctx, admin, do+" ROLE %I LOGIN PASSWORD %L", one.name, one.password)
}

func create(ctx context.Context, admin *pgx.Conn, name, owner string) error {
	var there bool
	if err := admin.QueryRow(ctx, "SELECT EXISTS (SELECT FROM pg_database WHERE datname = $1)", name).Scan(&there); err != nil || there {
		return err
	}
	if owner == "" {
		return run(ctx, admin, "CREATE DATABASE %I", name)
	}
	return run(ctx, admin, "CREATE DATABASE %I OWNER %I", name, owner)
}

// run fills names and values in with PostgreSQL's own quoting, since a statement like these takes no parameters.
func run(ctx context.Context, admin *pgx.Conn, statement string, values ...string) error {
	var text string
	if err := admin.QueryRow(ctx, "SELECT format($1, VARIADIC $2::text[])", statement, values).Scan(&text); err != nil {
		return err
	}
	_, err := admin.Exec(ctx, text)
	return err
}

// roles runs Stego's own file, which makes the roles and says what each may do. It takes their logins away for a moment, so it
// runs only when it is new, and a note on the owner's role says which one ran last.
func roles(ctx context.Context, as *pgx.ConnConfig, owner account) error {
	file, err := os.ReadFile(os.Getenv("ROLES_FILE"))
	if err != nil {
		return err
	}
	as.Database = owner.database
	admin, err := pgx.ConnectConfig(ctx, as)
	if err != nil {
		return err
	}
	defer admin.Close(ctx)
	mark := fmt.Sprintf("roles.sql %x", sha256.Sum256(file))
	var last *string
	err = admin.QueryRow(ctx, "SELECT shobj_description(oid, 'pg_authid') FROM pg_roles WHERE rolname = $1", owner.name).Scan(&last)
	if err != nil && !errors.Is(err, pgx.ErrNoRows) {
		return err
	}
	if last != nil && *last == mark {
		return nil
	}
	if _, err := admin.PgConn().Exec(ctx, string(file)).ReadAll(); err != nil {
		return err
	}
	return run(ctx, admin, "COMMENT ON ROLE %I IS %L", owner.name, mark)
}

func wait(ctx context.Context) error {
	spicedb, ctx, err := spicedb(ctx)
	if err != nil {
		return err
	}
	defer spicedb.Close()
	answer, err := healthpb.NewHealthClient(spicedb).Check(ctx, &healthpb.HealthCheckRequest{})
	if err == nil && answer.Status != healthpb.HealthCheckResponse_SERVING {
		err = errors.New("SpiceDB isn't ready yet")
	}
	return err
}

// encode is how Stego writes a name into SpiceDB.
var encode = base64.RawURLEncoding.EncodeToString

func service() string {
	if name := os.Getenv("SERVICE"); name != "" {
		return name
	}
	return "opentuner"
}

func operator(ctx context.Context, id string) error {
	// Stego knows a person by who vouches for them and their id there.
	err := grant(ctx, service(), "operator", encode([]byte(os.Getenv("STEGO_AUTHN_ISSUER")))+"|"+encode([]byte(id)))
	if err == nil {
		log.Print("The operator may open tenants.")
	}
	return err
}

// everyone opens the tenant with Stego's own function for it, as the service itself would for an operator who asks.
func everyone(ctx context.Context, tenant string) error {
	db, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	if err != nil {
		return err
	}
	defer db.Close(ctx)
	err = pgx.BeginFunc(ctx, db, func(tx pgx.Tx) error {
		if _, err := tx.Exec(ctx, "SELECT set_config('app.tenant', $1, true)", tenant); err != nil {
			return err
		}
		_, err := tx.Exec(ctx, "SELECT stego_provision_tenant($1)", tenant)
		return err
	})
	if err != nil {
		return err
	}
	if err := grant(ctx, encode([]byte(tenant))+"/"+encode([]byte(service())), "anyone", "*"); err != nil {
		return err
	}
	log.Print("Everyone who can sign in may take part.")
	return nil
}

func grant(ctx context.Context, on, relation, user string) error {
	spicedb, ctx, err := spicedb(ctx)
	if err != nil {
		return err
	}
	defer spicedb.Close()
	_, err = v1.NewPermissionsServiceClient(spicedb).WriteRelationships(ctx, &v1.WriteRelationshipsRequest{Updates: []*v1.RelationshipUpdate{{
		Operation: v1.RelationshipUpdate_OPERATION_TOUCH,
		Relationship: &v1.Relationship{
			Resource: &v1.ObjectReference{ObjectType: "service", ObjectId: on},
			Relation: relation,
			Subject:  &v1.SubjectReference{Object: &v1.ObjectReference{ObjectType: "user", ObjectId: user}},
		},
	}}})
	return err
}

// spicedb connects as the service does, from the same settings.
func spicedb(ctx context.Context) (*grpc.ClientConn, context.Context, error) {
	key, err := os.ReadFile(os.Getenv("STEGO_SPICEDB_KEY_FILE"))
	if err != nil {
		return nil, nil, err
	}
	secure := insecure.NewCredentials()
	if os.Getenv("STEGO_SPICEDB_INSECURE_LOOPBACK") != "1" {
		if secure, err = credentials.NewClientTLSFromFile(os.Getenv("STEGO_SPICEDB_CA_FILE"), ""); err != nil {
			return nil, nil, err
		}
	}
	spicedb, err := grpc.NewClient(os.Getenv("STEGO_SPICEDB_ENDPOINT"), grpc.WithTransportCredentials(secure))
	if err != nil {
		return nil, nil, err
	}
	return spicedb, metadata.AppendToOutgoingContext(ctx, "authorization", "Bearer "+strings.TrimSpace(string(key))), nil
}
