FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends perl perl-tk libdbi-perl libdbd-sqlite3-perl libxml-simple-perl libxml-parser-perl libnet-ldap-perl libpdf-api2-perl libpdf-table-perl libxml2-utils xvfb xauth poppler-utils python3 locales && rm -rf /var/lib/apt/lists/*
ENV LANG=C.UTF-8 LC_ALL=C.UTF-8
WORKDIR /work
