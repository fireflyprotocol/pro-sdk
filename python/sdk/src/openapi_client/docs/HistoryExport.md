# HistoryExport


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **str** | Export ID | 
**status** | [**HistoryExportStatus**](HistoryExportStatus.md) |  | 
**generated_at_millis** | **int** | When the export was generated, in milliseconds since Unix epoch. Present only once the export is ready. | [optional] 
**row_count** | **int** | Number of data rows in the export. Present only once the export is ready. | [optional] 
**size_bytes** | **int** | Size of the zip file in bytes. Present only once the export is ready. | [optional] 
**url** | **str** | Presigned S3 URL to download the zip. Present only once the export is ready; valid for a short, limited time. | [optional] 

## Example

```python
from openapi_client.models.history_export import HistoryExport

# TODO update the JSON string below
json = "{}"
# create an instance of HistoryExport from a JSON string
history_export_instance = HistoryExport.from_json(json)
# print the JSON string representation of the object
print(HistoryExport.to_json())

# convert the object into a dict
history_export_dict = history_export_instance.to_dict()
# create an instance of HistoryExport from a dict
history_export_from_dict = HistoryExport.from_dict(history_export_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


