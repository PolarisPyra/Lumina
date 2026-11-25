=== FUN_1400561c0 1400561c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400561c0(undefined8 *param_1,undefined8 param_2,undefined4 param_3)

{
  int iVar1;
  undefined4 uVar2;
  undefined8 *puVar3;
  undefined8 uVar4;
  undefined1 auStack_68 [32];
  undefined8 *local_48;
  undefined8 local_38;
  ulonglong local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  *param_1 = 0;
  local_30 = 0;
  local_38 = 0;
  iVar1 = GdipCreateFontFamilyFromName(L"Meiryo",0,&local_38);
  local_30 = local_30 & 0xffffffff00000000;
  *(int *)(param_1 + 1) = iVar1;
  uVar4 = local_38;
  if (iVar1 != 0) {
    puVar3 = DAT_140406a00;
    if (DAT_140406a00 == (undefined8 *)0x0) {
      DAT_140406a00 = &DAT_140406a08;
      uVar2 = GdipGetGenericFontFamilySansSerif(&DAT_140406a08);
      puVar3 = DAT_140406a00;
      *(undefined4 *)(DAT_140406a00 + 1) = uVar2;
    }
    uVar4 = *puVar3;
    iVar1 = *(int *)(puVar3 + 1);
    *(int *)(param_1 + 1) = iVar1;
    if (iVar1 != 0) goto LAB_1400562cc;
  }
  local_48 = param_1;
  iVar1 = GdipCreateFont(uVar4,param_3,0,3);
  *(int *)(param_1 + 1) = iVar1;
  if (iVar1 != 0) {
    puVar3 = DAT_140406a00;
    if (DAT_140406a00 == (undefined8 *)0x0) {
      DAT_140406a00 = &DAT_140406a08;
      uVar2 = GdipGetGenericFontFamilySansSerif(&DAT_140406a08);
      puVar3 = DAT_140406a00;
      *(undefined4 *)(DAT_140406a00 + 1) = uVar2;
    }
    iVar1 = *(int *)(puVar3 + 1);
    uVar4 = *puVar3;
    *(int *)(param_1 + 1) = iVar1;
    if (iVar1 == 0) {
      local_48 = param_1;
      uVar2 = GdipCreateFont(uVar4,param_3,0,3);
      *(undefined4 *)(param_1 + 1) = uVar2;
    }
  }
LAB_1400562cc:
  GdipDeleteFontFamily(local_38);
  return param_1;
}


=== FUN_140048ee0 140048ee0

void FUN_140048ee0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined4 uVar6;
  undefined8 local_18;
  longlong *plStack_10;
  
  local_18 = 0;
  plStack_10 = (longlong *)0x0;
  uVar6 = FUN_14004a930(0,&local_18,0);
  plVar5 = plStack_10;
  *(undefined4 *)(param_1 + 800) = uVar6;
  if (plStack_10 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_10 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_10)(plStack_10);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return;
}


