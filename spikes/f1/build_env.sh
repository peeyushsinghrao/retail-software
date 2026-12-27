#!/bin/bash
# Reproduces the F-1 test database from scratch. Usage: ./build_env.sh <dbname>
set -e; cd /home/user/f1-spike; export PATH=/home/user/f1-spike/bin:$PATH; DB=${1:-f1_c}; PY=./venv/bin/python; O="$PY odoo/odoo-bin -c odoo.conf"
su postgres -c "psql -q -X -c 'drop database if exists $DB' -c 'create database $DB owner odoo_f1'"
$O -d $DB -i base --without-demo=all --stop-after-init > logs/base_$DB.log 2>&1
sed "s/env.cr.commit()/env.cr.commit()/" tests/00_company.py | $PY odoo/odoo-bin shell -c odoo.conf -d $DB --no-http 2>&1 | grep "company ok"
$O -d $DB -i point_of_sale,l10n_in,l10n_in_pos,stock_account,purchase,purchase_stock,product_expiry,l10n_in_sale --without-demo=all --stop-after-init > logs/install_$DB.log 2>&1
for f in 02_fixtures 025_stockcfg 03_stock; do $PY odoo/odoo-bin shell -c odoo.conf -d $DB --no-http < tests/$f.py 2>&1 | grep -E "^(FIXTURES|STOCKCFG|STOCK|Traceback|.*Error)" | cut -c1-300; done
echo BUILT $DB
