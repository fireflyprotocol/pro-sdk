# HistoryExportResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **str** | Export ID | 
**status** | [**HistoryExportStatus**](HistoryExportStatus.md) |  | 

## Example

```python
from openapi_client.models.history_export_response import HistoryExportResponse

# TODO update the JSON string below
json = "{}"
# create an instance of HistoryExportResponse from a JSON string
history_export_response_instance = HistoryExportResponse.from_json(json)
# print the JSON string representation of the object
print(HistoryExportResponse.to_json())

# convert the object into a dict
history_export_response_dict = history_export_response_instance.to_dict()
# create an instance of HistoryExportResponse from a dict
history_export_response_from_dict = HistoryExportResponse.from_dict(history_export_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


