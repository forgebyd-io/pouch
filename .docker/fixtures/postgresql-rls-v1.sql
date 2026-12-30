ALTER TABLE smoke_item ENABLE ROW LEVEL SECURITY;

CREATE POLICY case_tenant ON smoke_item
    USING (tenant = current_setting('pouch.tenant', true))
    WITH CHECK (tenant = current_setting('pouch.tenant', true));

GRANT SELECT, INSERT, UPDATE ON smoke_item TO :"case_role";

CREATE TABLE case_marker (value VARCHAR(40) NOT NULL);
GRANT SELECT, INSERT ON case_marker TO :"case_role";
