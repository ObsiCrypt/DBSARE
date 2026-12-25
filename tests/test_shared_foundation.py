import json
import logging
import pytest
from dbsare.config import Config, default_data_dir
from dbsare.errors import DBSAREError, ErrorCode
from dbsare.identifiers import correlation_scope,current_correlation_id,is_valid_id,new_id,require_id
from dbsare.logging import JSONFormatter

def test_uuid_and_correlation_scope():
    value=new_id()
    assert is_valid_id(value) and require_id(value)==value
    with correlation_scope(value):
        assert current_correlation_id()==value
    assert current_correlation_id() is None
    with pytest.raises(ValueError): require_id("bad")

def test_config_is_portable_and_observe_only(tmp_path,monkeypatch):
    monkeypatch.setenv("DBSARE_DATA_DIR",str(tmp_path/"env"))
    assert Config.from_env(data_dir=str(tmp_path/"override")).data_dir==str(tmp_path/"override")
    with pytest.raises(DBSAREError): Config.from_env(mode="active")
    with pytest.raises(DBSAREError): Config(data_dir="relative")

def test_linux_xdg_data_dir(tmp_path,monkeypatch):
    monkeypatch.setattr("dbsare.config.platform.system",lambda:"Linux")
    assert default_data_dir({"XDG_DATA_HOME":str(tmp_path)})==tmp_path/"dbsare"

def test_log_redaction():
    record=logging.LogRecord("unit",logging.INFO,"",0,"test",(),None)
    record.fields={"api_token":"secret-value","status":"ok"}
    result=json.loads(JSONFormatter().format(record))
    assert result["fields"]["api_token"]=="[REDACTED]"
    assert "secret-value" not in json.dumps(result)

def test_error_envelope():
    result=DBSAREError(ErrorCode.POLICY_DENIED,"denied").as_dict()
    assert result["schema_version"]==1 and result["code"]=="policy_denied"
