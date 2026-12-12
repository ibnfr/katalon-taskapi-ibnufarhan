import static com.kms.katalon.core.checkpoint.CheckpointFactory.findCheckpoint
import static com.kms.katalon.core.testcase.TestCaseFactory.findTestCase
import static com.kms.katalon.core.testdata.TestDataFactory.findTestData
import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import com.kms.katalon.core.checkpoint.Checkpoint as Checkpoint
import com.kms.katalon.core.configuration.RunConfiguration as RunConfiguration
import com.kms.katalon.core.mobile.keyword.MobileBuiltInKeywords as Mobile
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.testcase.TestCase as TestCase
import com.kms.katalon.core.testdata.TestData as TestData
import com.kms.katalon.core.testobject.ResponseObject as ResponseObject
import com.kms.katalon.core.testobject.TestObject as TestObject
import com.kms.katalon.core.util.KeywordUtil as KeywordUtil
import com.kms.katalon.core.util.internal.PathUtil as PathUtil
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webui.keyword.WebUiBuiltInKeywords as WebUI
import groovy.json.JsonSlurper as JsonSlurper
import internal.GlobalVariable as GlobalVariable

ResponseObject response = WS.sendRequest(findTestObject('Books/POST_Create_Book_Invalid_PageCount', [('title') : title, ('pageCount') : pageCount]))

'Validasi status code 400 Bad Request'
WS.verifyResponseStatusCode(response, 400)

def error = new JsonSlurper().parseText(response.getResponseText())
KeywordUtil.logInfo('Response error: ' + response.getResponseText())
WS.verifyEqual(error.status, 400)
'Pesan validasi harus menyebut field pageCount'
WS.verifyEqual(response.getResponseText().toLowerCase().contains('pagecount'), true)
