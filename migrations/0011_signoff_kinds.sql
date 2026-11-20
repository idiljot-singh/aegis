ALTER TABLE signoffs DROP CONSTRAINT signoffs_content_kind_check;
ALTER TABLE signoffs ADD CONSTRAINT signoffs_content_kind_check CHECK (content_kind IN ('rule_set','crosswalk'));
