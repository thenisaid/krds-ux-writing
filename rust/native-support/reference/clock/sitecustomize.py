"""Reference processes only: explicitly pinned local naive datetime."""
import datetime
import os
_datetime = datetime.datetime
class FixedDatetime(_datetime):
    @classmethod
    def now(cls, tz=None):
        value = _datetime.fromisoformat(os.environ['KRDS_OWL_NOW'])
        return value if tz is None else value.replace(tzinfo=tz)
datetime.datetime = FixedDatetime

