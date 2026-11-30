# HistoryExport

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | [**uuid::Uuid**](uuid::Uuid.md) | Export ID | 
**status** | [**models::HistoryExportStatus**](HistoryExportStatus.md) |  | 
**generated_at_millis** | Option<**i64**> | When the export was generated, in milliseconds since Unix epoch. Present only once the export is ready. | [optional]
**row_count** | Option<**i64**> | Number of data rows in the export. Present only once the export is ready. | [optional]
**size_bytes** | Option<**i64**> | Size of the zip file in bytes. Present only once the export is ready. | [optional]
**url** | Option<**String**> | Presigned S3 URL to download the zip. Present only once the export is ready; valid for a short, limited time. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


