"""Record a real local subprocess failure at the facade boundary."""
import json
import os
from pathlib import Path
here=Path(__file__).resolve().parent
limit=os.sysconf('SC_ARG_MAX')
(here.parent/'assets/process-limits.json').write_text(json.dumps({'arg_max':limit,'platform':os.uname().sysname})+'\n')
source=here/'switch-inputs.jsonl'
lines=source.read_text().splitlines()[:18]
lines.append(json.dumps({'fn':'switchAi','args':[{'id':'argv-too-large','files':{},'steps':[['local','x'*(limit*4)]]}]}))
source.write_text('\n'.join(lines)+'\n')
print(json.dumps({'arg_max':limit,'cases':len(lines)}))

