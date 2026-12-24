-- Give the seeded `python` runtime a default PYTHONPATH of `.`.
--
-- Released scripts run with the version root as their working directory, so
-- `.` resolves to the directory holding the project code and its top-level
-- packages (such as `gm_api`) are importable without every script patching
-- `sys.path` itself. Only fill the key when it is absent: an explicit
-- PYTHONPATH or any other environment chosen by the administrator is kept.
-- Re-running this migration is a no-op.
UPDATE runtime_settings
SET execution_runtimes = (
  SELECT json_group_array(json(item))
  FROM (
    SELECT CASE
             WHEN json_extract(value, '$.id') = 'python'
               AND (json_type(value, '$.env') IS NULL OR json_type(value, '$.env') = 'null')
               THEN json_set(value, '$.env', json('{"PYTHONPATH":"."}'))
             WHEN json_extract(value, '$.id') = 'python'
               AND json_type(value, '$.env') = 'object'
               AND json_extract(value, '$.env.PYTHONPATH') IS NULL
               THEN json_set(value, '$.env.PYTHONPATH', '.')
             ELSE value
           END AS item,
           key AS position
    FROM json_each(runtime_settings.execution_runtimes)
    ORDER BY position
  )
)
WHERE id = 1;
